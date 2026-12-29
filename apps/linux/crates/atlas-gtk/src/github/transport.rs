//! The real transport: libsoup, blocking the calling thread, which belongs on a worker. Each request gets a session of its own, so
//! that nothing a worker thread touches is shared with another; the connection is not reused, which is cheap at one poll in minutes.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use atlas_core::CancelToken;
use atlas_github::{Headers, Request, Response, Transport, TransportError};
use gtk::gio::prelude::*;
use gtk::glib::translate::IntoGlib;
use gtk::{gio, glib};
use soup::prelude::*;

const TIMEOUT_SECONDS: u32 = 30;

pub struct SoupTransport;

fn failed(text: impl ToString) -> TransportError {
    TransportError::Failed(text.to_string())
}

/// Stops the request when the token is set, from a thread that ends with the request.
struct Watch {
    done: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Watch {
    fn start(cancel: &CancelToken, cancellable: &gio::Cancellable) -> Self {
        let done = Arc::new(AtomicBool::new(false));
        let (cancel, cancellable, flag) = (cancel.clone(), cancellable.clone(), done.clone());
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                if cancel.is_cancelled() {
                    cancellable.cancel();
                    return;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        });
        Self { done, thread: Some(thread) }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Transport for SoupTransport {
    fn send(&self, request: &Request, cancel: &CancelToken) -> Result<Response, TransportError> {
        let message = soup::Message::new(&request.method, &request.url).map_err(failed)?;
        if let Some(headers) = message.request_headers() {
            for (name, value) in request.headers.iter().filter(|(name, _)| !name.eq_ignore_ascii_case("content-type")) {
                headers.append(name, value);
            }
        }
        if request.no_redirect {
            message.add_flags(soup::MessageFlags::NO_REDIRECT);
        }
        if let Some(body) = &request.body {
            message.set_request_body_from_bytes(request.header("content-type"), Some(&glib::Bytes::from(body)));
        }
        let session = soup::Session::builder().timeout(TIMEOUT_SECONDS).build();
        let cancellable = gio::Cancellable::new();
        let body = {
            let _watch = Watch::start(cancel, &cancellable);
            session.send_and_read(&message, Some(&cancellable))
        };
        let body = body.map_err(|error| {
            if error.matches(gio::IOErrorEnum::Cancelled) { TransportError::Cancelled } else { failed(error.message()) }
        })?;
        let mut headers = Headers::new();
        if let Some(received) = message.response_headers() {
            received.foreach(|name, value| {
                headers
                    .entry(name.to_ascii_lowercase())
                    .and_modify(|joined| *joined = format!("{joined}, {value}"))
                    .or_insert_with(|| value.to_string());
            });
        }
        Ok(Response { status: message.status().into_glib() as u16, headers, body: body.to_vec() })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::process::{Child, Command, Stdio};
    use std::time::Instant;

    use atlas_github::GitHubError;
    use atlas_github::client::Client;
    use atlas_github::endpoints::Endpoints;
    use atlas_github::fetch_pull_requests::{FetchScope, fetch_pull_requests};
    use atlas_github::pull_request::{CheckCounts, ChecksState, ReviewState};
    use atlas_github::token_info::check_token;

    use super::*;

    fn get(url: &str) -> Request {
        Request {
            method: "GET".into(),
            url: url.into(),
            headers: vec![
                ("Authorization".into(), "bearer t".into()),
                ("User-Agent".into(), "git-atlas-linux".into()),
                ("If-None-Match".into(), "\"v1\"".into()),
            ],
            body: None,
            no_redirect: false,
        }
    }

    // One canned answer per connection. What the server read of each request (its head and its body) comes back from `join`.
    fn serve(answers: Vec<Vec<u8>>) -> (u16, std::thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        listener.set_nonblocking(true).expect("non-blocking");
        let port = listener.local_addr().expect("address").port();
        let server = std::thread::spawn(move || {
            let (mut seen, deadline) = (Vec::new(), Instant::now() + Duration::from_secs(15));
            for answer in answers {
                let mut socket = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
                        Err(_) => return seen,
                    }
                };
                socket.set_nonblocking(false).expect("blocking");
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && socket.read(&mut byte).is_ok_and(|n| n == 1) {
                    head.push(byte[0]);
                }
                let text = String::from_utf8_lossy(&head).into_owned();
                let length = text
                    .lines()
                    .find_map(|line| {
                        line.to_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                let mut body = vec![0u8; length];
                let _ = socket.read_exact(&mut body);
                seen.push(format!("{text}{}", String::from_utf8_lossy(&body)));
                let _ = socket.write_all(&answer);
            }
            seen
        });
        (port, server)
    }

    #[test]
    fn a_request_goes_out_as_given_and_the_answer_comes_back_with_lower_case_header_names() {
        let answer = b"HTTP/1.1 200 OK\r\nETag: \"v2\"\r\nLink: <http://x/n?page=2>; rel=\"next\"\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]".to_vec();
        let (port, server) = serve(vec![answer]);
        let response = SoupTransport
            .send(&get(&format!("http://127.0.0.1:{port}/notifications?all=true")), &CancelToken::new())
            .unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"[]");
        assert_eq!(response.headers["etag"], "\"v2\"");
        assert_eq!(response.headers["link"], "<http://x/n?page=2>; rel=\"next\"");
        let seen = server.join().unwrap().remove(0).to_lowercase();
        assert!(seen.starts_with("get /notifications?all=true http/1.1"), "{seen}");
        for line in ["authorization: bearer t", "user-agent: git-atlas-linux", "if-none-match: \"v1\""] {
            assert!(seen.contains(line), "{line} in {seen}");
        }
    }

    #[test]
    fn a_body_goes_out_with_its_content_type() {
        let (port, server) =
            serve(vec![b"HTTP/1.1 205 Reset Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()]);
        let request = Request {
            method: "PUT".into(),
            url: format!("http://127.0.0.1:{port}/notifications"),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: Some(br#"{"a":1}"#.to_vec()),
            no_redirect: false,
        };
        let response = SoupTransport.send(&request, &CancelToken::new()).unwrap();
        assert_eq!((response.status, response.body.len()), (205, 0));
        let seen = server.join().unwrap().remove(0);
        assert!(seen.starts_with("PUT /notifications HTTP/1.1"), "{seen}");
        assert!(seen.to_lowercase().contains("content-type: application/json"), "{seen}");
        assert!(seen.ends_with(r#"{"a":1}"#), "{seen}");
        assert_eq!(seen.to_lowercase().matches("content-type").count(), 1, "the type is sent once");
    }

    #[test]
    fn an_error_status_is_an_answer_and_not_a_failure() {
        let (port, server) = serve(vec![
            b"HTTP/1.1 304 Not Modified\r\nX-Poll-Interval: 90\r\nConnection: close\r\n\r\n".to_vec(),
            b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}".to_vec(),
        ]);
        let base = format!("http://127.0.0.1:{port}/x");
        let first = SoupTransport.send(&get(&base), &CancelToken::new()).unwrap();
        assert_eq!((first.status, first.headers["x-poll-interval"].as_str()), (304, "90"));
        assert_eq!(SoupTransport.send(&get(&base), &CancelToken::new()).unwrap().status, 401);
        server.join().unwrap();
    }

    #[test]
    fn nobody_listening_is_a_failure_with_words() {
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        match SoupTransport.send(&get(&format!("http://127.0.0.1:{port}/")), &CancelToken::new()) {
            Err(TransportError::Failed(text)) => assert!(!text.is_empty()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_request_marked_no_redirect_gets_the_redirect_itself() {
        let (port, server) = serve(vec![
            b"HTTP/1.1 302 Found\r\nLocation: https://release-assets.example/x?sig=1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                .to_vec(),
        ]);
        let request = Request { no_redirect: true, ..get(&format!("http://127.0.0.1:{port}/asset")) };
        let response = SoupTransport.send(&request, &CancelToken::new()).unwrap();
        assert_eq!(response.status, 302);
        assert_eq!(
            response.headers.get("location").map(String::as_str),
            Some("https://release-assets.example/x?sig=1")
        );
        assert_eq!(server.join().unwrap().len(), 1, "one request, the redirect was not followed");
    }

    #[test]
    fn a_cancel_ends_a_request_that_is_waiting_for_its_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let silent = std::thread::spawn(move || {
            let held = listener.accept();
            std::thread::sleep(Duration::from_secs(3));
            drop(held);
        });
        let cancel = CancelToken::new();
        let stopper = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            stopper.cancel();
        });
        let started = Instant::now();
        assert_eq!(
            SoupTransport.send(&get(&format!("http://127.0.0.1:{port}/")), &cancel),
            Err(TransportError::Cancelled)
        );
        assert!(started.elapsed() < Duration::from_secs(2), "took {:?}", started.elapsed());
        silent.join().unwrap();
    }

    struct Mock {
        child: Child,
        base: String,
    }

    impl Drop for Mock {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    // The macOS app's stand-in for the GitHub API (node, read only): invented data on loopback, one made-up token.
    fn mock() -> Option<Mock> {
        let script =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../apps/macos/tools/mock-github.mts");
        if !script.exists() || !Command::new("node").arg("--version").output().is_ok_and(|out| out.status.success()) {
            eprintln!("skipped: needs node and the macOS tools");
            return None;
        }
        let mut child = Command::new("node")
            .args(["--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"])
            .arg(&script)
            .arg("0")
            .stdout(Stdio::piped())
            .spawn()
            .expect("node starts");
        let mut line = String::new();
        BufReader::new(child.stdout.take().expect("piped"))
            .read_line(&mut line)
            .expect("the server says where it listens");
        let base = line.split_whitespace().nth(1).expect("an address").to_string();
        Some(Mock { child, base })
    }

    fn client(mock: &Mock, token: &'static str) -> Client {
        Client::new(Endpoints::new("github.com", Some(&mock.base)), Box::new(SoupTransport), move || {
            Some(token.to_string())
        })
    }

    #[test]
    fn the_token_check_and_the_pull_request_fetch_run_against_the_stand_in_server() {
        let Some(mock) = mock() else { return };
        let signed_in = client(&mock, "mock-token");
        let info = check_token(&signed_in).unwrap();
        assert_eq!(info.login, "mira-k");
        assert!(info.scopes.iter().any(|scope| scope == "repo") && !info.missing_repo_scope());
        assert!(info.avatar_url.is_some_and(|url| url.starts_with(&mock.base)));

        let result = fetch_pull_requests(&signed_in, &FetchScope::default()).unwrap();
        assert!(result.warnings.is_empty() && !result.saml_blocked);
        assert_eq!((result.mine.len(), result.review.len()), (4, 3), "the board has four of mine and three to review");
        assert!(result.mine.iter().all(|pr| pr.url.starts_with("https://github.com/lumen-labs/")));
        let rate_limiter = result.mine.iter().find(|pr| pr.number == 421).unwrap();
        assert_eq!(
            (rate_limiter.checks, rate_limiter.review, rate_limiter.has_pending_review_requests),
            (ChecksState::Pending, ReviewState::Required, true)
        );
        assert_eq!(rate_limiter.check_counts, Some(CheckCounts { passed: 2, failed: 0, pending: 3 }));
        assert!(
            result
                .mine
                .iter()
                .any(|pr| pr.number == 421 && pr.repo == "lumen-labs/harbor-api" && pr.author == "mira-k")
        );
        assert!(
            result
                .mine
                .iter()
                .filter(|pr| !pr.author_is_bot)
                .all(|pr| pr.author_avatar.as_deref().is_some_and(|url| url.starts_with(&mock.base)))
        );

        assert_eq!(check_token(&client(&mock, "wrong")).unwrap_err(), GitHubError::Rejected);
    }

    #[test]
    fn the_detail_of_a_pull_request_is_read_with_its_checks_reviewers_and_files() {
        use atlas_github::fetch_pull_detail::fetch_pull_request_detail;
        use atlas_github::pull_detail::{CheckStatus, Lifecycle};
        let Some(mock) = mock() else { return };
        let signed_in = client(&mock, "mock-token");
        let open =
            fetch_pull_request_detail(&signed_in, "lumen-labs/harbor-api", 421).unwrap().expect("the board has it");
        assert_eq!(
            (open.lifecycle, open.changed_files, open.files.len(), open.requested_reviewers.len(), open.checks.len()),
            (Lifecycle::Open, 14, 14, 2, 5)
        );
        assert_eq!(open.checks.iter().filter(|check| check.status == CheckStatus::Passed).count(), 2);
        assert!(!open.branch.is_empty() && open.base == "main", "{} -> {}", open.branch, open.base);
        let merged =
            fetch_pull_request_detail(&signed_in, "lumen-labs/harbor-api", 418).unwrap().expect("the board has it");
        assert_eq!((merged.lifecycle, merged.files.len()), (Lifecycle::Merged, 9));
        assert_eq!(fetch_pull_request_detail(&signed_in, "lumen-labs/harbor-api", 99999).unwrap(), None);
        assert_eq!(
            fetch_pull_request_detail(&client(&mock, "wrong"), "lumen-labs/harbor-api", 421).unwrap_err(),
            GitHubError::Rejected
        );
    }

    #[test]
    fn the_conversation_of_a_pull_request_is_read_with_its_comments_reviews_and_threads() {
        use atlas_github::conversation_view::{Entry, timeline};
        use atlas_github::fetch_pull_conversation::fetch_pull_conversation;
        use atlas_github::pull_conversation::ReviewVerdict;
        let Some(mock) = mock() else { return };
        let signed_in = client(&mock, "mock-token");
        let open =
            fetch_pull_conversation(&signed_in, "lumen-labs/harbor-api", 421).unwrap().expect("the board has it");
        assert_eq!(
            (open.comments.len(), open.reviews.len(), open.threads.len(), open.commit_count, open.labels.len()),
            (3, 2, 2, 9, 3)
        );
        assert!(open.description_html.contains("<h2>What</h2>") && open.description_html.contains("task-list-item"));
        assert_eq!(open.reviews[0].verdict, ReviewVerdict::ChangesRequested);
        assert_eq!(
            (open.threads[0].path.as_str(), open.threads[0].line, open.threads[1].is_resolved),
            ("src/rate-limit/limiter.ts", Some(14), true)
        );
        assert!(open.threads[0].comments[0].diff_hunk.starts_with("@@"));
        assert_eq!(open.comments[1].association, "Owner");
        assert_eq!(timeline(&open).iter().filter(|entry| matches!(entry, Entry::Thread(_))).count(), 2);
        let plain =
            fetch_pull_conversation(&signed_in, "lumen-labs/copper-ui", 231).unwrap().expect("the board has it");
        assert_eq!((plain.comments.len(), plain.merge_status.as_str()), (0, "CLEAN"));
        assert_eq!(fetch_pull_conversation(&signed_in, "lumen-labs/harbor-api", 99999).unwrap(), None);
        assert_eq!(
            fetch_pull_conversation(&client(&mock, "wrong"), "lumen-labs/harbor-api", 421).unwrap_err(),
            GitHubError::Rejected
        );
    }

    #[test]
    fn the_files_of_a_pull_request_are_read_with_their_patches() {
        use atlas_core::diff_model::DiffLineKind;
        use atlas_core::status::ChangeStatus;
        use atlas_github::fetch_pull_file_patches::fetch_pull_file_patches;
        let Some(mock) = mock() else { return };
        let signed_in = client(&mock, "mock-token");
        let files =
            fetch_pull_file_patches(&signed_in, "lumen-labs/harbor-api", 421).unwrap().expect("the board has it");
        assert_eq!(files.len(), 14);
        let limiter = files.iter().find(|file| file.path == "src/rate-limit/limiter.ts").unwrap();
        let diff = limiter.diff();
        assert_eq!((diff.additions, diff.deletions, diff.hunks.len()), (6, 2, 1));
        assert!(
            diff.hunks[0].header.starts_with("@@ -10,8 +10,12 @@")
                && diff.hunks[0].lines.iter().any(|line| line.kind == DiffLineKind::Removed)
        );
        let moved = files.iter().find(|file| file.path == "scripts/seed-quotas.ts").unwrap();
        assert_eq!((moved.status, moved.old_path.as_deref()), (ChangeStatus::R, Some("scripts/seed.ts")));
        let bare = files.iter().find(|file| file.path == "package.json").unwrap();
        assert!(bare.patch.is_none() && bare.diff().note.unwrap().starts_with("GitHub does not send the diff"));
        let plain =
            fetch_pull_file_patches(&signed_in, "lumen-labs/copper-ui", 231).unwrap().expect("the board has it");
        assert_eq!(plain.len(), 3);
        assert_eq!(fetch_pull_file_patches(&signed_in, "lumen-labs/harbor-api", 99999).unwrap(), None);
        assert_eq!(
            fetch_pull_file_patches(&client(&mock, "wrong"), "lumen-labs/harbor-api", 421).unwrap_err(),
            GitHubError::Rejected
        );
    }

    #[test]
    fn the_inbox_is_read_with_the_etag_and_a_read_thread_changes_it() {
        use atlas_github::fetch_notifications::{Poll, mark_done, mark_read, mute_thread, poll_notifications};
        let Some(mock) = mock() else { return };
        let signed_in = client(&mock, "mock-token");
        let Poll::Updated { items, etag, interval } =
            poll_notifications(&signed_in, None, atlas_github::inbox_scope::InboxMode::default()).unwrap()
        else {
            panic!("the first read has a list")
        };
        assert_eq!((items.len(), items.iter().filter(|item| item.unread).count(), interval), (7, 4, 60.0));
        let first = items.iter().find(|item| item.id == "1001").unwrap();
        assert_eq!(
            (first.reason.as_str(), first.number, first.web_url.as_str()),
            ("review_requested", Some(231), "https://github.com/lumen-labs/copper-ui/pull/231")
        );
        let etag = etag.expect("the stand-in sends an ETag");
        assert_eq!(
            poll_notifications(&signed_in, Some(&etag), atlas_github::inbox_scope::InboxMode::default()).unwrap(),
            Poll::Unchanged { interval: 60.0 },
            "nothing changed, so GitHub answers 304"
        );

        mark_read(&signed_in, "1001").unwrap();
        let Poll::Updated { items, etag: changed, .. } =
            poll_notifications(&signed_in, Some(&etag), atlas_github::inbox_scope::InboxMode::default()).unwrap()
        else {
            panic!("a thread was read, so the list is new")
        };
        assert!(!items.iter().find(|item| item.id == "1001").unwrap().unread);
        assert_ne!(changed.as_deref(), Some(etag.as_str()));

        mute_thread(&signed_in, "1002").unwrap();
        mark_done(&signed_in, "1002").unwrap();
        let Poll::Updated { items, .. } =
            poll_notifications(&signed_in, changed.as_deref(), atlas_github::inbox_scope::InboxMode::default())
                .unwrap()
        else {
            panic!("a thread is gone")
        };
        assert_eq!(items.len(), 6);
        assert!(items.iter().all(|item| item.id != "1002"));
        assert_eq!(
            poll_notifications(&client(&mock, "wrong"), None, atlas_github::inbox_scope::InboxMode::default())
                .unwrap_err(),
            GitHubError::Rejected
        );
    }
}

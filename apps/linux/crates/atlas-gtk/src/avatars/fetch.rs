//! The request for one picture: libsoup on the main loop, no thread of its own. Nothing but the address goes out (no cookie, no
//! token); what comes back is accepted only as a small image.

use gtk::glib::translate::IntoGlib;
use gtk::prelude::*;
use gtk::{gio, glib};
use soup::prelude::*;

// Gravatar answers a few KiB for a 54 px picture; anything near this is not a picture to show in a circle.
pub const MAX_BYTES: usize = 256 * 1024;
const CHUNK: usize = 16 * 1024;

pub enum Fetched {
    Image(glib::Bytes),
    /// The service has no picture (404), or what it sent is not one: not worth asking again soon.
    Missing,
    /// No answer, or one that says "later" (a 5xx, 429): worth another try after a while.
    Failed,
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Read,
    Missing,
    Failed,
}

fn judge(status: i32, content_type: Option<&str>, length: i64) -> Verdict {
    match status {
        200 => {}
        408 | 429 | 500..=599 => return Verdict::Failed,
        _ => return Verdict::Missing,
    }
    let image = content_type.is_some_and(|text| text.trim().to_ascii_lowercase().starts_with("image/"));
    if image && length <= MAX_BYTES as i64 { Verdict::Read } else { Verdict::Missing }
}

pub fn session() -> soup::Session {
    soup::Session::builder().user_agent("git-atlas-linux").timeout(10).idle_timeout(10).max_conns_per_host(4).build()
}

pub async fn fetch(session: &soup::Session, url: &str) -> Fetched {
    let Ok(message) = soup::Message::new("GET", url) else { return Fetched::Missing };
    if let Some(headers) = message.request_headers() {
        headers.append("Accept", "image/*");
    }
    let Ok(stream) = session.send_future(&message, glib::Priority::LOW).await else { return Fetched::Failed };
    let headers = message.response_headers();
    let content_type = headers.as_ref().and_then(|headers| headers.one("Content-Type"));
    let length = headers.as_ref().map_or(0, |headers| headers.content_length());
    match judge(message.status().into_glib(), content_type.as_deref(), length) {
        Verdict::Read => read_bounded(&stream).await,
        Verdict::Missing => Fetched::Missing,
        Verdict::Failed => Fetched::Failed,
    }
}

// The headers can lie or be absent (a chunked body), so the body is cut off at the limit however it was announced.
async fn read_bounded(stream: &gio::InputStream) -> Fetched {
    let mut body = Vec::new();
    loop {
        match stream.read_bytes_future(CHUNK, glib::Priority::LOW).await {
            Ok(chunk) if chunk.is_empty() => break,
            Ok(chunk) if body.len() + chunk.len() > MAX_BYTES => return Fetched::Missing,
            Ok(chunk) => body.extend_from_slice(&chunk),
            Err(_) => return Fetched::Failed,
        }
    }
    if body.is_empty() { Fetched::Missing } else { Fetched::Image(glib::Bytes::from_owned(body)) }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn only_a_200_with_an_image_of_a_sane_size_is_read() {
        assert_eq!(judge(200, Some("image/png"), 3_000), Verdict::Read);
        assert_eq!(judge(200, Some(" Image/JPEG; q=1"), 0), Verdict::Read);
        assert_eq!(judge(200, Some("text/html"), 100), Verdict::Missing);
        assert_eq!(judge(200, None, 100), Verdict::Missing);
        assert_eq!(judge(200, Some("image/png"), MAX_BYTES as i64 + 1), Verdict::Missing);
        assert_eq!(judge(404, Some("image/png"), 100), Verdict::Missing);
        assert_eq!(judge(403, None, 0), Verdict::Missing);
        assert_eq!(judge(302, None, 0), Verdict::Missing);
        for status in [408, 429, 500, 503, 599] {
            assert_eq!(judge(status, None, 0), Verdict::Failed, "{status}");
        }
    }

    // One canned answer per connection; the requests the server saw come back from `join`.
    fn serve(answers: Vec<Vec<u8>>) -> (u16, JoinHandle<Vec<String>>) {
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
                seen.push(String::from_utf8_lossy(&head).into_owned());
                let _ = socket.write_all(&answer);
            }
            seen
        });
        (port, server)
    }

    fn answer(status: &str, content_type: &str, body: &[u8], extra: &str) -> Vec<u8> {
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n",
            body.len()
        );
        [head.as_bytes(), body].concat()
    }

    fn get(path: &str, answers: Vec<Vec<u8>>) -> (Fetched, Vec<String>) {
        let (port, server) = serve(answers);
        let context = glib::MainContext::new();
        let result = context
            .with_thread_default(|| {
                context.block_on(async { fetch(&session(), &format!("http://127.0.0.1:{port}{path}")).await })
            })
            .expect("a main context");
        (result, server.join().expect("server"))
    }

    #[test]
    fn a_picture_comes_back_as_its_bytes_and_the_request_says_no_more_than_it_must() {
        let (result, seen) = get("/avatar/abc?s=54&d=404", vec![answer("200 OK", "image/png", b"PNGBYTES", "")]);
        assert!(matches!(&result, Fetched::Image(bytes) if &bytes[..] == b"PNGBYTES"));
        let request = seen[0].to_ascii_lowercase();
        assert!(request.starts_with("get /avatar/abc?s=54&d=404 http/1.1"), "{request}");
        assert!(request.contains("user-agent: git-atlas-linux"), "{request}");
        assert!(request.contains("accept: image/*"), "{request}");
        assert!(
            !request.contains("cookie") && !request.contains("authorization") && !request.contains("referer"),
            "{request}"
        );
    }

    #[test]
    fn no_picture_a_page_and_an_oversize_body_are_missing() {
        assert!(matches!(get("/a", vec![answer("404 Not Found", "text/plain", b"no", "")]).0, Fetched::Missing));
        assert!(matches!(get("/a", vec![answer("200 OK", "text/html", b"<html>", "")]).0, Fetched::Missing));
        let big = vec![7u8; MAX_BYTES + 1];
        assert!(matches!(get("/a", vec![answer("200 OK", "image/png", &big, "")]).0, Fetched::Missing));
        assert!(matches!(get("/a", vec![answer("200 OK", "image/png", b"", "")]).0, Fetched::Missing));
    }

    #[test]
    fn a_body_that_outgrows_its_announced_length_is_still_cut_off_at_the_limit() {
        let mut lying = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nConnection: close\r\n\r\n".to_vec();
        lying.extend(std::iter::repeat_n(1u8, MAX_BYTES + 5_000));
        assert!(matches!(get("/a", vec![lying]).0, Fetched::Missing));
    }

    #[test]
    fn a_server_that_says_later_or_is_not_there_is_failed_not_missing() {
        assert!(matches!(get("/a", vec![answer("503 Service Unavailable", "text/plain", b"", "")]).0, Fetched::Failed));
        assert!(matches!(get("/a", vec![answer("429 Too Many Requests", "text/plain", b"", "")]).0, Fetched::Failed));
        let port = TcpListener::bind("127.0.0.1:0").expect("a port").local_addr().expect("address").port();
        let context = glib::MainContext::new();
        let closed = context
            .with_thread_default(|| {
                context.block_on(async { fetch(&session(), &format!("http://127.0.0.1:{port}/a")).await })
            })
            .expect("a main context");
        assert!(matches!(closed, Fetched::Failed));
    }

    // The one test that leaves this machine. It sends the hash of an address nobody has, never a real one. Run it by hand:
    // cargo test -p atlas-gtk real_gravatar -- --ignored
    #[test]
    #[ignore = "needs the network"]
    fn real_gravatar_answers_a_picture_for_its_identicon_default_and_404_when_there_is_none() {
        let hash = "d2f1927a621c536bf72d7694f17e3cab683b855a6f22b024804b02e0dff12cc1";
        let ask = |query: &str| {
            let context = glib::MainContext::new();
            context
                .with_thread_default(|| {
                    context.block_on(async {
                        fetch(&session(), &format!("https://gravatar.com/avatar/{hash}?{query}")).await
                    })
                })
                .expect("a main context")
        };
        assert!(matches!(ask("s=54&d=identicon"), Fetched::Image(bytes) if bytes.len() > 100));
        assert!(matches!(ask("s=54&d=404"), Fetched::Missing));
    }

    #[test]
    fn a_redirect_to_the_picture_is_followed() {
        let answers = vec![
            answer("302 Found", "text/plain", b"", "Location: /real\r\n"),
            answer("200 OK", "image/png", b"PNGBYTES", ""),
        ];
        let (result, seen) = get("/start", answers);
        assert!(matches!(&result, Fetched::Image(bytes) if &bytes[..] == b"PNGBYTES"));
        assert_eq!(seen.len(), 2);
    }
}

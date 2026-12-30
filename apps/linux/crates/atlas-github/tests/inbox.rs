mod support;

use atlas_github::GitHubError;
use atlas_github::fetch_notifications::{Poll, mark_done, mark_read, mute_thread, poll_notifications};
use atlas_github::inbox_scope::{InboxMode, MODES};
use serde_json::{Value, json};
use support::{Stub, answer, client, ok};

fn thread(id: &str) -> Value {
    json!({
        "id": id, "unread": true, "reason": "mention", "updated_at": "2026-12-16T09:00:00Z",
        "subject": {"title": format!("thread {id}"), "url": format!("https://api.github.com/repos/acme/tool/issues/{id}"), "type": "Issue"},
        "repository": {"full_name": "acme/tool", "html_url": "https://github.com/acme/tool"},
    })
}

fn items_of(poll: Poll) -> Vec<String> {
    match poll {
        Poll::Updated { items, .. } => items.into_iter().map(|item| item.id).collect(),
        Poll::Unchanged { .. } => panic!("expected a list"),
    }
}

#[test]
fn the_first_poll_asks_for_the_whole_inbox_without_the_done_ones() {
    let stub = Stub::new(|_, _| ok(&json!([thread("11")]).to_string()));
    poll_notifications(&client(&stub), None, InboxMode::default()).unwrap();
    let requests = stub.requests();
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].url, "https://api.github.com/notifications?all=true&is_done=false&per_page=50");
    assert_eq!(requests[0].header("if-none-match"), None);
    assert_eq!(requests[0].header("authorization"), Some("bearer test-token"));
}

#[test]
fn the_etag_and_the_wait_come_from_the_first_page() {
    let stub = Stub::new(|_, _| {
        answer(200, &json!([thread("11")]).to_string(), &[("etag", "W/\"abc\""), ("x-poll-interval", "120")])
    });
    match poll_notifications(&client(&stub), None, InboxMode::default()).unwrap() {
        Poll::Updated { items, etag, interval } => {
            assert_eq!((items.len(), etag.as_deref(), interval), (1, Some("W/\"abc\""), 120.0))
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn without_the_headers_the_wait_is_a_minute_and_there_is_no_etag() {
    let stub = Stub::new(|_, _| ok("[]"));
    match poll_notifications(&client(&stub), None, InboxMode::default()).unwrap() {
        Poll::Updated { items, etag, interval } => assert_eq!((items.len(), etag, interval), (0, None, 60.0)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_poll_with_the_etag_sends_it_and_a_304_is_an_unchanged_inbox_with_the_wait() {
    let stub = Stub::new(|_, _| answer(304, "", &[("x-poll-interval", "90"), ("etag", "W/\"abc\"")]));
    assert_eq!(
        poll_notifications(&client(&stub), Some("W/\"abc\""), InboxMode::default()).unwrap(),
        Poll::Unchanged { interval: 90.0 }
    );
    assert_eq!(stub.requests().len(), 1, "no second page is read for an inbox that did not change");
    assert_eq!(stub.requests()[0].header("if-none-match"), Some("W/\"abc\""));
}

#[test]
fn the_pages_are_followed_and_only_the_first_carries_the_etag() {
    let stub = Stub::new(|request, call| match call {
        1 => answer(
            200,
            &json!([thread("1"), thread("2")]).to_string(),
            &[("etag", "W/\"first\""), ("link", "<https://api.github.com/notifications?page=2>; rel=\"next\"")],
        ),
        2 => {
            assert_eq!(request.url, "https://api.github.com/notifications?page=2");
            answer(200, &json!([thread("3")]).to_string(), &[("etag", "W/\"second\"")])
        }
        _ => panic!("a third page was asked for"),
    });
    match poll_notifications(&client(&stub), Some("W/\"old\""), InboxMode::default()).unwrap() {
        Poll::Updated { items, etag, .. } => {
            assert_eq!(items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ["1", "2", "3"]);
            assert_eq!(etag.as_deref(), Some("W/\"first\""), "the ETag is the first page's");
        }
        other => panic!("{other:?}"),
    }
    let requests = stub.requests();
    assert_eq!(requests[0].header("if-none-match"), Some("W/\"old\""));
    assert_eq!(requests[1].header("if-none-match"), None);
}

#[test]
fn at_most_six_pages_are_read() {
    let stub = Stub::new(|_, call| {
        answer(
            200,
            &json!([thread(&call.to_string())]).to_string(),
            &[("link", "<https://api.github.com/notifications?page=9>; rel=\"next\"")],
        )
    });
    assert_eq!(
        items_of(poll_notifications(&client(&stub), None, InboxMode::default()).unwrap()),
        ["1", "2", "3", "4", "5", "6"]
    );
    assert_eq!(stub.requests().len(), 6);
}

#[test]
fn a_thread_that_cannot_be_read_is_skipped_and_the_others_kept() {
    let stub =
        Stub::new(|_, _| ok(&json!([thread("1"), {"id": "1010", "unread": true}, null, thread("2")]).to_string()));
    assert_eq!(items_of(poll_notifications(&client(&stub), None, InboxMode::default()).unwrap()), ["1", "2"]);
}

#[test]
fn a_refused_token_a_server_error_and_a_wrong_answer_are_errors() {
    let code = |status: u16, body: &str| {
        poll_notifications(&client(&Stub::new(move |_, _| answer(status, "", &[]))), None, InboxMode::default())
            .map_err(|e| (status, e, body.to_string()))
    };
    assert_eq!(code(401, "").unwrap_err().1, GitHubError::Rejected);
    assert!(matches!(code(404, "").unwrap_err().1, GitHubError::Api(_)));
    let unreadable = poll_notifications(&client(&Stub::new(|_, _| ok("<html>"))), None, InboxMode::default());
    assert!(matches!(unreadable, Err(GitHubError::Api(_))), "{unreadable:?}");
}

#[test]
fn reading_done_and_muting_send_the_methods_github_expects() {
    let stub = Stub::new(|_, _| answer(205, "", &[]));
    let client = client(&stub);
    mark_read(&client, "1001").unwrap();
    mark_done(&client, "1001").unwrap();
    mute_thread(&client, "1001").unwrap();
    let requests = stub.requests();
    let sent: Vec<(&str, &str)> =
        requests.iter().map(|request| (request.method.as_str(), request.url.as_str())).collect();
    assert_eq!(
        sent,
        [
            ("PATCH", "https://api.github.com/notifications/threads/1001"),
            ("DELETE", "https://api.github.com/notifications/threads/1001"),
            ("PUT", "https://api.github.com/notifications/threads/1001/subscription"),
        ]
    );
    let body: Value = serde_json::from_slice(requests[2].body.as_deref().unwrap()).unwrap();
    assert_eq!(body, json!({"ignored": true}));
    assert!(requests[0].body.is_none() && requests[1].body.is_none());
}

#[test]
fn a_slash_in_an_id_stays_in_the_one_path_segment() {
    let stub = Stub::new(|_, _| answer(204, "", &[]));
    mark_done(&client(&stub), "a/b").unwrap();
    assert_eq!(stub.requests()[0].url, "https://api.github.com/notifications/threads/a%2Fb");
}

#[test]
fn a_refusal_of_an_action_is_an_error_the_caller_can_put_back() {
    let stub = Stub::new(|_, _| answer(403, "{}", &[]));
    assert!(mark_done(&client(&stub), "1").is_err());
    let refused = Stub::new(|_, _| answer(401, "", &[]));
    assert_eq!(mute_thread(&client(&refused), "1"), Err(GitHubError::Rejected));
}

#[test]
fn each_mode_asks_for_its_own_inbox_and_the_page_size_is_always_last() {
    let want = [
        (InboxMode::NotDone, "https://api.github.com/notifications?all=true&is_done=false&per_page=50"),
        (InboxMode::Unread, "https://api.github.com/notifications?per_page=50"),
        (
            InboxMode::Participating,
            "https://api.github.com/notifications?all=true&is_done=false&participating=true&per_page=50",
        ),
    ];
    assert_eq!(want.len(), MODES.len());
    for (mode, url) in want {
        let stub = Stub::new(|_, _| ok("[]"));
        poll_notifications(&client(&stub), None, mode).unwrap();
        let sent = stub.requests();
        assert_eq!((sent.len(), sent[0].method.as_str(), sent[0].url.as_str()), (1, "GET", url), "{mode:?}");
    }
}

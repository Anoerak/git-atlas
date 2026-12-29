mod support;

use atlas_github::GitHubError;
use atlas_github::fetch_pull_detail::fetch_pull_request_detail;
use serde_json::{Value, json};
use support::{Stub, client, ok};

fn files(from: usize, count: usize, more: bool) -> Value {
    let nodes: Vec<Value> = (from..from + count)
        .map(|i| json!({"path": format!("src/file-{i}.rs"), "additions": 1, "deletions": 0, "changeType": "MODIFIED"}))
        .collect();
    json!({"nodes": nodes, "pageInfo": {"hasNextPage": more, "endCursor": (from + count).to_string()}})
}

fn first_page(more: bool) -> String {
    json!({"data": {"repository": {"pullRequest": {"number": 9, "url": "https://github.com/acme/tool/pull/9", "state": "OPEN", "files": files(0, 100, more)}}}}).to_string()
}

fn later_page(from: usize, count: usize, more: bool) -> String {
    json!({"data": {"repository": {"pullRequest": {"files": files(from, count, more)}}}}).to_string()
}

fn body(request: &atlas_github::Request) -> Value {
    serde_json::from_slice(request.body.as_deref().unwrap()).unwrap()
}

#[test]
fn the_query_names_the_repository_and_the_number() {
    let stub = Stub::new(|_, _| ok(&first_page(false)));
    let detail = fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!((detail.number, detail.repo.as_str(), detail.files.len()), (9, "acme/tool", 100));
    let requests = stub.requests();
    assert_eq!(requests.len(), 1, "one page of files means one request");
    assert_eq!(requests[0].url, "https://api.github.com/graphql");
    let variables = &body(&requests[0])["variables"];
    assert_eq!(
        (variables["owner"].as_str(), variables["name"].as_str(), variables["number"].as_i64()),
        (Some("acme"), Some("tool"), Some(9))
    );
    assert!(body(&requests[0])["query"].as_str().unwrap().contains("reviewRequests"));
}

#[test]
fn the_files_after_the_first_hundred_are_read_with_the_cursor() {
    let stub = Stub::new(|request, call| {
        let sent = body(request);
        if call == 1 {
            return ok(&first_page(true));
        }
        assert_eq!(sent["variables"]["after"], "100");
        assert!(sent["query"].as_str().unwrap().contains("$after"));
        ok(&later_page(100, 50, false))
    });
    let detail = fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!(detail.files.len(), 150);
    assert_eq!(detail.files[149].path, "src/file-149.rs");
    assert_eq!(stub.requests().len(), 2);
}

#[test]
fn a_pull_request_with_more_files_than_five_pages_stops_at_five() {
    let stub = Stub::new(
        |_, call| if call == 1 { ok(&first_page(true)) } else { ok(&later_page((call - 1) * 100, 100, true)) },
    );
    let detail = fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!((stub.requests().len(), detail.files.len()), (5, 500));
}

#[test]
fn a_later_page_that_fails_leaves_the_files_already_read() {
    let stub =
        Stub::new(|_, call| if call == 1 { ok(&first_page(true)) } else { ok(r#"{"errors":[{"message":"boom"}]}"#) });
    let detail = fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!(detail.files.len(), 100);
}

#[test]
fn a_missing_pull_request_or_an_address_that_is_not_owner_and_name_is_none() {
    let stub = Stub::new(|_, _| ok(r#"{"data":{"repository":{"pullRequest":null}}}"#));
    assert_eq!(fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap(), None);
    let stub = Stub::new(|_, _| panic!("no request for a bad address"));
    for bad in ["acme", "acme/", "/tool", "a/b/c", ""] {
        assert_eq!(fetch_pull_request_detail(&client(&stub), bad, 9).unwrap(), None, "{bad:?}");
    }
}

#[test]
fn a_refused_token_is_an_error() {
    let stub = Stub::new(|_, _| support::answer(401, r#"{"message":"Bad credentials"}"#, &[]));
    assert_eq!(fetch_pull_request_detail(&client(&stub), "acme/tool", 9).unwrap_err(), GitHubError::Rejected);
}

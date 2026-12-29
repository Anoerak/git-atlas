mod support;

use atlas_github::GitHubError;
use atlas_github::fetch_pull_conversation::fetch_pull_conversation;
use atlas_github::pull_detail::Lifecycle;
use serde_json::{Value, json};
use support::{Stub, client, ok};

fn answer() -> String {
    json!({"data": {"repository": {"pullRequest": {
        "number": 9, "title": "T", "url": "https://github.com/acme/tool/pull/9", "state": "OPEN", "bodyHTML": "<p>Body</p>",
        "comments": {"totalCount": 1, "nodes": [{"id": "IC_1", "bodyHTML": "<p>Hi</p>", "createdAt": "2026-12-16T09:00:00Z"}]},
    }}}})
    .to_string()
}

fn body(request: &atlas_github::Request) -> Value {
    serde_json::from_slice(request.body.as_deref().unwrap()).unwrap()
}

#[test]
fn the_query_names_the_repository_and_the_number_and_asks_for_the_html() {
    let stub = Stub::new(|_, _| ok(&answer()));
    let found = fetch_pull_conversation(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!(
        (found.number, found.repo.as_str(), found.lifecycle, found.comments.len()),
        (9, "acme/tool", Lifecycle::Open, 1)
    );
    assert_eq!(found.description_html, "<p>Body</p>");
    let requests = stub.requests();
    assert_eq!((requests.len(), requests[0].url.as_str()), (1, "https://api.github.com/graphql"));
    let sent = body(&requests[0]);
    let variables = &sent["variables"];
    assert_eq!(
        (variables["owner"].as_str(), variables["name"].as_str(), variables["number"].as_i64()),
        (Some("acme"), Some("tool"), Some(9))
    );
    let query = sent["query"].as_str().unwrap();
    assert!(query.contains("bodyHTML") && query.contains("reviewThreads(first: 30)"), "{query}");
}

#[test]
fn a_missing_pull_request_or_an_address_that_is_not_owner_and_name_is_none() {
    let stub = Stub::new(|_, _| ok(r#"{"data":{"repository":{"pullRequest":null}}}"#));
    assert_eq!(fetch_pull_conversation(&client(&stub), "acme/tool", 9).unwrap(), None);
    let stub = Stub::new(|_, _| panic!("no request for a bad address"));
    for bad in ["acme", "acme/", "/tool", "a/b/c", ""] {
        assert_eq!(fetch_pull_conversation(&client(&stub), bad, 9).unwrap(), None, "{bad:?}");
    }
}

#[test]
fn a_refused_token_is_an_error() {
    let stub = Stub::new(|_, _| support::answer(401, r#"{"message":"Bad credentials"}"#, &[]));
    assert_eq!(fetch_pull_conversation(&client(&stub), "acme/tool", 9).unwrap_err(), GitHubError::Rejected);
}

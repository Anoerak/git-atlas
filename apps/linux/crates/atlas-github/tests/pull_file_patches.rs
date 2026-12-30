mod support;

use atlas_github::GitHubError;
use atlas_github::fetch_pull_file_patches::fetch_pull_file_patches;
use serde_json::{Value, json};
use support::{Stub, answer, client, ok};

fn files(from: usize, count: usize) -> Value {
    Value::Array((from..from + count).map(|at| json!({"filename": format!("src/f{at}.rs"), "status": "modified", "additions": 1, "deletions": 0, "patch": "@@ -1 +1 @@\n-a\n+b"})).collect())
}

#[test]
fn the_files_are_asked_for_a_hundred_a_page_and_read_into_patches() {
    let stub = Stub::new(|_, _| ok(&files(0, 3).to_string()));
    let found = fetch_pull_file_patches(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!(found.len(), 3);
    assert_eq!(found[2].path, "src/f2.rs");
    let requests = stub.requests();
    assert_eq!(
        (requests.len(), requests[0].url.as_str()),
        (1, "https://api.github.com/repos/acme/tool/pulls/9/files?per_page=100")
    );
}

#[test]
fn the_pages_are_followed_by_the_link_header_up_to_five() {
    let stub = Stub::new(|request, call| {
        let next = format!("<https://api.github.com/page/{}>; rel=\"next\"", call + 1);
        assert!(call == 1 || request.url == format!("https://api.github.com/page/{call}"), "{}", request.url);
        answer(200, &files((call - 1) * 100, 100).to_string(), &[("Link", next.as_str())])
    });
    let found = fetch_pull_file_patches(&client(&stub), "acme/tool", 9).unwrap().unwrap();
    assert_eq!(found.len(), 500);
    assert_eq!(stub.requests().len(), 5);
    let two = Stub::new(|_, call| {
        if call == 1 {
            answer(200, &files(0, 100).to_string(), &[("Link", "<https://api.github.com/page/2>; rel=\"next\"")])
        } else {
            ok(&files(100, 50).to_string())
        }
    });
    assert_eq!(fetch_pull_file_patches(&client(&two), "acme/tool", 9).unwrap().unwrap().len(), 150);
    assert_eq!(two.requests().len(), 2);
}

#[test]
fn a_missing_pull_request_or_an_address_that_is_not_owner_and_name_is_none() {
    let stub = Stub::new(|_, _| answer(404, r#"{"message":"Not Found"}"#, &[]));
    assert_eq!(fetch_pull_file_patches(&client(&stub), "acme/tool", 9).unwrap(), None);
    let stub = Stub::new(|_, _| panic!("no request for a bad address"));
    for bad in ["acme", "acme/", "/tool", "a/b/c", ""] {
        assert_eq!(fetch_pull_file_patches(&client(&stub), bad, 9).unwrap(), None, "{bad:?}");
    }
}

#[test]
fn a_later_page_that_fails_fails_the_read_and_a_refused_token_is_an_error() {
    let stub = Stub::new(|_, call| {
        if call == 1 {
            answer(200, &files(0, 100).to_string(), &[("Link", "<https://api.github.com/page/2>; rel=\"next\"")])
        } else {
            answer(404, "{}", &[])
        }
    });
    assert_eq!(
        fetch_pull_file_patches(&client(&stub), "acme/tool", 9).unwrap_err(),
        GitHubError::Api("GitHub returned 404".into())
    );
    let stub = Stub::new(|_, _| answer(401, r#"{"message":"Bad credentials"}"#, &[]));
    assert_eq!(fetch_pull_file_patches(&client(&stub), "acme/tool", 9).unwrap_err(), GitHubError::Rejected);
}

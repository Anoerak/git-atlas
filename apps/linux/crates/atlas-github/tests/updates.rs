//! The two requests of a package download: where the file is, asked with the token and without following the redirect, and the file
//! itself, asked for with no credentials.

mod support;

use atlas_github::GitHubError;
use atlas_github::updates::fetch_releases;
use support::{Stub, answer, client, ok};

const API_ASSET: &str = "https://api.github.com/repos/Anoerak/git-atlas/releases/assets/7";
const SIGNED: &str = "https://release-assets.githubusercontent.com/x/y?sig=a%2Fb&se=2026";

#[test]
fn the_location_is_asked_with_the_token_and_the_redirect_is_not_followed() {
    let stub = Stub::new(|_, _| answer(302, "", &[("Location", SIGNED)]));
    let found = client(&stub).asset_location(API_ASSET).expect("an address");
    assert_eq!(found, SIGNED);
    let request = &stub.requests()[0];
    assert!(request.no_redirect);
    assert_eq!(request.header("authorization"), Some("bearer test-token"));
    assert_eq!(request.header("accept"), Some("application/octet-stream"));
    assert_eq!(stub.requests().len(), 1);
}

#[test]
fn a_location_that_is_missing_unsafe_or_not_a_redirect_is_refused() {
    for (status, headers) in [
        (302, vec![]),
        (302, vec![("Location", "http://plain.example/x")]),
        (302, vec![("Location", "https://a.example/x y")]),
        (302, vec![("Location", "file:///etc/passwd")]),
        (200, vec![]),
        (404, vec![]),
        (403, vec![]),
    ] {
        let stub = Stub::new(move |_, _| answer(status, "{}", &headers));
        assert!(client(&stub).asset_location(API_ASSET).is_err(), "{status}");
    }
}

#[test]
fn the_file_is_fetched_with_no_token_and_no_redirect() {
    let stub = Stub::new(|_, _| ok("package bytes"));
    let bytes = client(&stub).fetch_plain(SIGNED, 1000).expect("the file");
    assert_eq!(bytes, b"package bytes");
    let request = &stub.requests()[0];
    assert_eq!(request.url, SIGNED);
    assert!(request.no_redirect);
    assert_eq!(request.header("authorization"), None, "the token never goes to the other host");
    assert_eq!(request.headers.len(), 2);
}

#[test]
fn a_file_that_is_too_long_moved_again_or_refused_is_an_error_and_a_bad_address_sends_nothing() {
    let stub = Stub::new(|_, _| ok("0123456789"));
    assert!(client(&stub).fetch_plain(SIGNED, 9).is_err());
    assert!(client(&stub).fetch_plain(SIGNED, 10).is_ok());
    let moved = Stub::new(|_, _| answer(302, "", &[("Location", SIGNED)]));
    assert!(client(&moved).fetch_plain(SIGNED, 10).is_err());
    let gone = Stub::new(|_, _| answer(403, "", &[]));
    assert!(matches!(client(&gone).fetch_plain(SIGNED, 10), Err(GitHubError::Api(_))));
    let silent = Stub::new(|_, _| ok("x"));
    assert!(client(&silent).fetch_plain("http://plain.example/x", 10).is_err());
    assert!(silent.requests().is_empty());
}

#[test]
fn the_releases_are_asked_with_the_last_etag_and_a_304_says_nothing_changed() {
    let stub = Stub::new(|request, _| {
        if request.header("if-none-match") == Some("\"v1\"") {
            answer(304, "", &[("ETag", "\"v1\"")])
        } else {
            answer(200, r#"[{"tag_name":"linux-edge"}]"#, &[("ETag", "\"v1\"")])
        }
    });
    let github = client(&stub);
    let first = fetch_releases(&github, None).expect("a list");
    assert_eq!((first.etag.as_deref(), first.not_modified), (Some("\"v1\""), false));
    assert_eq!(first.body[0]["tag_name"], "linux-edge");
    let again = fetch_releases(&github, first.etag.as_deref()).expect("not modified");
    assert!(again.not_modified);
    assert_eq!(stub.requests()[0].url, "https://api.github.com/repos/Anoerak/git-atlas/releases?per_page=30");
}

#[test]
fn a_304_gives_the_kept_list_and_nothing_kept_gives_an_error() {
    let stub = Stub::new(|_, _| answer(304, "", &[("ETag", "\"v1\"")]));
    let github = client(&stub);
    let kept = atlas_github::updates::Releases::from_text("\"v1\"\n[{\"tag_name\":\"linux-edge\"}]").expect("kept");
    let again = atlas_github::updates::refresh_releases(&github, Some(&kept)).expect("the kept list");
    assert_eq!(again.body[0]["tag_name"], "linux-edge");
    assert_eq!(stub.requests()[0].header("if-none-match"), Some("\"v1\""));
    assert!(atlas_github::updates::refresh_releases(&github, None).is_err());
}

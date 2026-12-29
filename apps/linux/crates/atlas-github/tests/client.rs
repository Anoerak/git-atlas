mod support;

use std::time::{Duration, Instant};

use atlas_core::CancelToken;
use atlas_github::token_info::check_token;
use atlas_github::{Client, Endpoints, GitHubError, TransportError};
use serde_json::json;
use support::{NOW, Stub, Waits, answer, client, client_for, ok};

fn graphql(client: &Client) -> Result<atlas_github::graphql::GraphqlResponse, GitHubError> {
    client.graphql("query { x }", json!({}))
}

#[test]
fn every_request_carries_the_token_and_no_other_credential() {
    let stub = Stub::new(|_, _| ok(r#"{"data":{"ok":true}}"#));
    client(&stub).graphql("query { viewer { login } }", json!({})).unwrap();
    let request = &stub.requests()[0];
    assert_eq!(request.header("Authorization"), Some("bearer test-token"));
    assert_eq!(request.header("User-Agent"), Some("git-atlas-linux"));
    assert_eq!((request.url.as_str(), request.method.as_str()), ("https://api.github.com/graphql", "POST"));
    let mut names: Vec<String> = request.headers.iter().map(|(name, _)| name.to_lowercase()).collect();
    names.sort();
    assert_eq!(names, ["accept", "authorization", "content-type", "user-agent"]);
    let body: serde_json::Value = serde_json::from_slice(request.body.as_ref().unwrap()).unwrap();
    assert_eq!(body["query"], "query { viewer { login } }");
}

#[test]
fn no_token_means_no_request() {
    let stub = Stub::new(|_, _| ok("{}"));
    let none = client_for(&stub, None, "github.com", &Waits::default());
    assert_eq!(graphql(&none).unwrap_err(), GitHubError::NotSignedIn);
    assert_eq!(none.rest_get("https://api.github.com/user", None).unwrap_err(), GitHubError::NotSignedIn);
    assert!(stub.requests().is_empty());
}

#[test]
fn a_rejected_token_is_not_retried() {
    let stub = Stub::new(|_, _| answer(401, "{}", &[]));
    assert_eq!(graphql(&client(&stub)).unwrap_err(), GitHubError::Rejected);
    assert_eq!(stub.requests().len(), 1);
}

#[test]
fn server_errors_are_retried_with_growing_waits() {
    let stub = Stub::new(|_, call| if call < 3 { answer(502, "", &[]) } else { ok(r#"{"data":{"n":1}}"#) });
    let waits = Waits::default();
    let response = graphql(&client_for(&stub, Some("t"), "github.com", &waits)).unwrap();
    assert_eq!(response.data["n"], 1);
    assert_eq!(waits.all(), [1.0, 2.0]);
}

#[test]
fn the_third_failure_ends_the_retries() {
    let stub = Stub::new(|_, _| answer(503, "", &[]));
    assert_eq!(graphql(&client(&stub)).unwrap_err(), GitHubError::Network("GitHub is unavailable (503)".into()));
    assert_eq!(stub.requests().len(), 3);
}

#[test]
fn a_short_rate_limit_wait_is_honoured_and_a_long_one_is_reported() {
    let short = Stub::new(
        |_, call| if call == 1 { answer(403, "", &[("retry-after", "2")]) } else { ok(r#"{"data":{"n":1}}"#) },
    );
    let waits = Waits::default();
    graphql(&client_for(&short, Some("t"), "github.com", &waits)).unwrap();
    assert_eq!(waits.all(), [2.0]);

    let long = Stub::new(|_, _| answer(429, "", &[("retry-after", "120")]));
    assert_eq!(graphql(&client(&long)).unwrap_err(), GitHubError::RateLimited { retry_at: NOW + 120 });
    assert_eq!(long.requests().len(), 1);

    let denied = Stub::new(|_, _| answer(403, "", &[]));
    assert_eq!(graphql(&client(&denied)).unwrap_err(), GitHubError::Api("GitHub denied access (403)".into()));
}

#[test]
fn the_reset_time_of_an_exhausted_limit_sets_the_wait() {
    let reset = (NOW + 500).to_string();
    let stub = Stub::new(move |_, _| answer(403, "", &[("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", &reset)]));
    assert_eq!(graphql(&client(&stub)).unwrap_err(), GitHubError::RateLimited { retry_at: NOW + 500 });
}

#[test]
fn graphql_errors_with_data_become_warnings_and_saml_is_flagged() {
    let body = r#"{"data":{"a":1},"errors":[{"message":"Could not resolve to a Repository"},{"message":"Resource protected by organization SAML enforcement"}]}"#;
    let response = graphql(&client(&Stub::new(move |_, _| ok(body)))).unwrap();
    assert_eq!(response.warnings, ["Could not resolve to a Repository"]);
    assert!(response.saml_blocked);
}

#[test]
fn graphql_without_data_is_an_error() {
    let with = |body: &'static str| graphql(&client(&Stub::new(move |_, _| ok(body)))).unwrap_err();
    assert_eq!(with(r#"{"errors":[{"message":"x","extensions":{"saml_failure":true}}]}"#), GitHubError::Saml);
    assert_eq!(with(r#"{"errors":[{"message":"Bad credentials"}]}"#), GitHubError::Api("Bad credentials".into()));
    assert_eq!(with(r#"{"errors":[]}"#), GitHubError::Api("GitHub returned no data".into()));
    assert_eq!(with("<html>"), GitHubError::Api("GitHub returned an unreadable response".into()));
    assert_eq!(
        with(r#"{"errors":[{"type":"RATE_LIMITED","message":"slow down"}]}"#),
        GitHubError::RateLimited { retry_at: NOW + 60 }
    );
}

#[test]
fn a_network_failure_is_retried_and_reported() {
    let stub =
        Stub::new(
            |_, call| if call < 2 { Err(TransportError::Failed("offline".into())) } else { ok(r#"{"data":{"n":1}}"#) },
        );
    let waits = Waits::default();
    let notes = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let sink = notes.clone();
    let client = client_for(&stub, Some("t"), "github.com", &waits)
        .on_retry(move |line| sink.lock().unwrap().push(line.to_string()));
    graphql(&client).unwrap();
    assert_eq!(waits.all(), [1.0]);
    assert_eq!(*notes.lock().unwrap(), ["Network error: offline; retrying in 1 s"]);
}

#[test]
fn rest_failures_are_told() {
    let code = |status: u16, headers: &'static [(&str, &str)], body: &'static str| {
        let stub = Stub::new(move |_, _| answer(status, body, headers));
        client(&stub).rest_get("https://api.github.com/user", None).unwrap_err()
    };
    assert_eq!(code(401, &[], ""), GitHubError::Rejected);
    assert_eq!(code(403, &[("x-github-sso", "required; url=https://example.invalid")], ""), GitHubError::Saml);
    assert_eq!(code(403, &[], "Resource protected by organization SAML enforcement"), GitHubError::Saml);
    assert_eq!(code(500, &[], ""), GitHubError::Network("GitHub is unavailable (500)".into()));
    assert_eq!(code(404, &[], ""), GitHubError::Api("GitHub returned 404".into()));
    assert_eq!(code(403, &[], "nope"), GitHubError::Api("GitHub denied access (403)".into()));
    assert_eq!(code(429, &[], ""), GitHubError::RateLimited { retry_at: NOW + 60 });
    assert_eq!(code(200, &[], "<html>"), GitHubError::Api("GitHub returned an unreadable response".into()));
}

#[test]
fn an_etag_turns_an_unchanged_answer_into_not_modified() {
    let stub = Stub::new(|request, _| {
        if request.header("If-None-Match") == Some("\"v1\"") {
            answer(304, "", &[("x-poll-interval", "90")])
        } else {
            answer(200, "[]", &[("etag", "\"v1\"")])
        }
    });
    let client = client(&stub);
    let url = "https://api.github.com/notifications";
    let first = client.rest_get(url, None).unwrap();
    assert!(!first.not_modified);
    assert_eq!(first.headers["etag"], "\"v1\"");
    let again = client.rest_get(url, Some("\"v1\"")).unwrap();
    assert!(again.not_modified);
    assert_eq!(again.headers["x-poll-interval"], "90");
}

#[test]
fn a_page_names_the_next_one() {
    let stub = Stub::new(|_, _| {
        answer(
            200,
            "[1]",
            &[(
                "link",
                "<https://api.github.com/n?page=2>; rel=\"next\", <https://api.github.com/n?page=5>; rel=\"last\"",
            )],
        )
    });
    assert_eq!(
        client(&stub).rest_get("https://api.github.com/n", None).unwrap().next.as_deref(),
        Some("https://api.github.com/n?page=2")
    );
}

#[test]
fn rest_writes_use_the_verb_and_the_body_they_are_given() {
    let stub = Stub::new(|_, _| answer(205, "", &[]));
    let api = client(&stub);
    api.rest_send("PATCH", &api.resolve("/notifications/threads/1"), None).unwrap();
    api.rest_send("PUT", &api.resolve("/notifications"), Some(&json!({"last_read_at": "2026-12-23T09:00:00Z"})))
        .unwrap();
    let calls: Vec<String> = stub.requests().iter().map(|r| format!("{} {}", r.method, r.url)).collect();
    assert_eq!(
        calls,
        ["PATCH https://api.github.com/notifications/threads/1", "PUT https://api.github.com/notifications"]
    );
    let requests = stub.requests();
    assert!(requests[0].body.is_none() && requests[0].header("Content-Type").is_none());
    assert_eq!(requests[1].header("Content-Type"), Some("application/json"));
    assert_eq!(
        String::from_utf8(requests[1].body.clone().unwrap()).unwrap(),
        r#"{"last_read_at":"2026-12-23T09:00:00Z"}"#
    );

    let failing = Stub::new(|_, _| answer(404, "", &[]));
    assert_eq!(
        client(&failing).rest_send("DELETE", "https://api.github.com/x", None).unwrap_err(),
        GitHubError::Api("GitHub returned 404".into())
    );
}

#[test]
fn the_tenant_and_server_endpoints_are_used() {
    let seen = Stub::new(|_, _| ok(r#"{"login":"someone"}"#));
    check_token(&client_for(&seen, Some("t"), "https://Acme.GHE.com/", &Waits::default())).unwrap();
    assert_eq!(seen.requests()[0].url, "https://api.acme.ghe.com/user");
    let server = Stub::new(|_, _| ok(r#"{"login":"someone"}"#));
    check_token(&client_for(&server, Some("t"), "git.corp.example", &Waits::default())).unwrap();
    assert_eq!(server.requests()[0].url, "https://git.corp.example/api/v3/user");
    assert_eq!(Endpoints::new("git.corp.example", None).rest, "https://git.corp.example/api/v3");
}

#[test]
fn the_token_check_reads_who_the_token_is_and_what_it_may_do() {
    let stub = Stub::new(|_, _| {
        answer(
            200,
            r#"{"login":"mira-k","name":"Mira K","avatar_url":"https://avatars/x.png","email":null}"#,
            &[
                ("x-oauth-scopes", "repo, read:org"),
                ("github-authentication-token-expiration", "2027-03-01 00:00:00 UTC"),
                ("x-github-sso", "required; url=https://github.com/orgs/acme/sso?authorization_request=abc"),
            ],
        )
    });
    let info = check_token(&client(&stub)).unwrap();
    assert_eq!((info.login.as_str(), info.name.as_deref(), info.email.as_deref()), ("mira-k", Some("Mira K"), None));
    assert_eq!(info.scopes, ["repo", "read:org"]);
    assert_eq!(info.expires, Some(1_803_859_200));
    assert!(info.sso_required && info.is_classic() && !info.missing_repo_scope());
    assert_eq!(info.sso_url.as_deref(), Some("https://github.com/orgs/acme/sso?authorization_request=abc"));
    assert_eq!(info.avatar_url.as_deref(), Some("https://avatars/x.png"));

    let nobody = Stub::new(|_, _| ok(r#"{"name":"x"}"#));
    assert_eq!(
        check_token(&client(&nobody)).unwrap_err(),
        GitHubError::Api("GitHub did not say who the token belongs to".into())
    );
}

#[test]
fn a_cancel_stops_a_request_before_it_starts_and_a_wait_before_it_ends() {
    let stub = Stub::new(|_, _| answer(502, "", &[]));
    let cancel = CancelToken::new();
    let cancelling = cancel.clone();
    let waiting = Client::new(Endpoints::new("github.com", None), Box::new(stub.clone()), || Some("t".to_string()))
        .with_clock(|| NOW)
        .with_sleep(move |_, _| cancelling.cancel())
        .with_cancel(cancel.clone());
    assert_eq!(graphql(&waiting).unwrap_err(), GitHubError::Cancelled);
    assert_eq!(stub.requests().len(), 1, "the wait after the first failure was cut short, so no second request");
    assert_eq!(graphql(&waiting).unwrap_err(), GitHubError::Cancelled);
    assert_eq!(stub.requests().len(), 1, "a cancelled token sends nothing");

    let slow = Stub::new(|_, _| answer(502, "", &[]));
    let token = CancelToken::new();
    let stopper = token.clone();
    let patient =
        Client::new(Endpoints::new("github.com", None), Box::new(slow), || Some("t".to_string())).with_cancel(token);
    let started = Instant::now();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        stopper.cancel();
    });
    assert_eq!(graphql(&patient).unwrap_err(), GitHubError::Cancelled);
    thread.join().unwrap();
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "the real wait is cut short by the cancel, took {:?}",
        started.elapsed()
    );
}

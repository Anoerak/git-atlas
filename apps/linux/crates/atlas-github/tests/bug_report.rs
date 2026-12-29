//! The issue a bug report makes: where it goes, what is sent with the token, and what is said when GitHub refuses it.

mod support;

use atlas_github::GitHubError;
use atlas_github::bug_report::{CreatedIssue, create_issue};
use serde_json::{Value, json};
use support::{Stub, answer, client};

const MADE: &str = r#"{"number": 17, "html_url": "https://github.com/Anoerak/git-atlas/issues/17"}"#;

#[test]
fn the_issue_is_posted_once_to_the_repository_with_the_text_as_data_and_the_bug_label() {
    let stub = Stub::new(|_, _| answer(201, MADE, &[]));
    let made = create_issue(&client(&stub), "It crashes", "## What happens\n\n`rm -rf` \"quoted\" {x}\n").unwrap();
    assert_eq!(made, CreatedIssue { number: 17, url: "https://github.com/Anoerak/git-atlas/issues/17".into() });
    let sent = stub.requests();
    assert_eq!(sent.len(), 1, "once: a repeat would make a second issue");
    assert_eq!(
        (sent[0].method.as_str(), sent[0].url.as_str()),
        ("POST", "https://api.github.com/repos/Anoerak/git-atlas/issues")
    );
    assert_eq!(sent[0].header("authorization"), Some("bearer test-token"));
    let body: Value = serde_json::from_slice(sent[0].body.as_ref().unwrap()).unwrap();
    assert_eq!(
        body,
        json!({"title": "It crashes", "body": "## What happens\n\n`rm -rf` \"quoted\" {x}\n", "labels": ["bug"]})
    );
}

#[test]
fn an_empty_or_long_title_and_an_empty_or_long_text_send_nothing() {
    let stub = Stub::new(|_, _| answer(201, MADE, &[]));
    let github = client(&stub);
    for (title, body) in [
        ("", "text"),
        ("   ", "text"),
        ("two\nlines", "text"),
        (&"t".repeat(257), "text"),
        ("title", ""),
        ("title", "  \n "),
        ("title", &"b".repeat(65_537)),
    ] {
        assert!(create_issue(&github, title, body).is_err(), "{title:?} {}", body.len());
    }
    assert!(stub.requests().is_empty());
}

#[test]
fn what_github_says_is_what_the_person_reads_and_an_answer_without_a_number_is_an_error() {
    let refused =
        Stub::new(|_, _| answer(403, r#"{"message": "Resource not accessible by personal access token"}"#, &[]));
    match create_issue(&client(&refused), "t", "b") {
        Err(error) => assert!(error.message().contains("Resource not accessible"), "{}", error.message()),
        Ok(_) => panic!("made an issue"),
    }
    let gone = Stub::new(|_, _| answer(404, r#"{"message": "Not Found"}"#, &[]));
    assert!(create_issue(&client(&gone), "t", "b").is_err());
    let rejected = Stub::new(|_, _| answer(401, r#"{"message": "Bad credentials"}"#, &[]));
    assert!(matches!(create_issue(&client(&rejected), "t", "b"), Err(GitHubError::Rejected)));
    for body in
        ["{}", r#"{"number": 0, "html_url": "https://x/1"}"#, r#"{"number": 3, "html_url": "javascript:alert(1)"}"#]
    {
        let odd = Stub::new(move |_, _| answer(201, body, &[]));
        assert!(create_issue(&client(&odd), "t", "b").is_err(), "{body}");
    }
}

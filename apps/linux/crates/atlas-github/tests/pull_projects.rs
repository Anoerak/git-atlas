//! The projects of a pull request: the one question it asks, the two writes it makes, what is refused before anything is sent and what
//! a refusal says.

mod support;

use atlas_github::GitHubError;
use atlas_github::pull_projects::*;
use serde_json::{Value, json};
use support::{Stub, client, ok};

fn body_of(stub: &Stub, at: usize) -> Value {
    serde_json::from_slice(stub.requests()[at].body.as_deref().expect("a body")).unwrap()
}

fn node(id: &str, title: &str) -> Value {
    json!({"id": id, "number": 3, "title": title, "url": "https://github.com/orgs/o/projects/3", "closed": false, "viewerCanUpdate": true})
}

#[test]
fn the_projects_are_read_with_one_question_and_mapped() {
    let answer = json!({"data": {"repository": {
        "projectsV2": {"nodes": [node("P_1", "Roadmap")]},
        "owner": {"projectsV2": {"nodes": [node("P_2", "Backlog")]}},
        "pullRequest": {"id": "PR_1", "projectItems": {"nodes": [{"id": "PVTI_1", "project": node("P_3", "Sprint"), "fieldValueByName": {"name": "Todo"}}]}}
    }}});
    let stub = Stub::new(move |_, _| ok(&answer.to_string()));
    let read = fetch_pull_projects(&client(&stub), "o/r", 7).unwrap();
    assert_eq!(read.offered.len(), 2);
    assert_eq!(read.items[0].status.as_deref(), Some("Todo"));
    assert_eq!(stub.requests().len(), 1);
    assert_eq!(body_of(&stub, 0)["variables"], json!({"owner": "o", "name": "r", "number": 7}));
    assert!(body_of(&stub, 0)["query"].as_str().unwrap().contains("projectItems"));
}

#[test]
fn a_field_github_refused_is_an_error_and_never_an_empty_list() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"repository":{"projectsV2":null,"owner":null,"pullRequest":{"id":"PR_1","projectItems":null}}},"errors":[{"type":"INSUFFICIENT_SCOPES","message":"Your token has not been granted the required scopes to execute this query."}]}"#,
        )
    });
    let result = fetch_pull_projects(&client(&stub), "o/r", 7);
    let Err(GitHubError::Api(text)) = result else { panic!("{result:?}") };
    assert!(looks_like_missing_scope(&text), "{text}");
    let stub = Stub::new(|_, _| ok(r#"{"data":{"repository":{"pullRequest":null}}}"#));
    assert!(fetch_pull_projects(&client(&stub), "o/r", 7).is_err(), "no pull request is not an empty list either");
}

#[test]
fn nothing_is_sent_for_a_name_that_is_not_a_pull_request() {
    let stub = Stub::new(|_, _| ok("{}"));
    for (repo, number) in [("o", 1), ("o/r/x", 1), ("/r", 1), ("o/", 1), ("o/r", 0), ("o/r", -2)] {
        assert!(fetch_pull_projects(&client(&stub), repo, number).is_err(), "{repo} {number}");
    }
    assert!(stub.requests().is_empty());
}

#[test]
fn a_change_adds_and_removes_with_the_ids_as_data_and_each_once() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"addProjectV2ItemById":{"item":{"id":"PVTI_9"}},"deleteProjectV2Item":{"deletedItemId":"PVTI_1"}}}"#,
        )
    });
    let changes = [
        Change::Remove { project_id: "P_3".into(), item_id: "PVTI_1".into(), title: "Sprint".into() },
        Change::Add { project_id: "P_1".into(), title: "Roadmap".into() },
    ];
    change_projects(&client(&stub), "PR_1", &changes).unwrap();
    assert_eq!(stub.requests().len(), 2);
    assert!(body_of(&stub, 0)["query"].as_str().unwrap().contains("deleteProjectV2Item"));
    assert_eq!(body_of(&stub, 0)["variables"], json!({"project": "P_3", "item": "PVTI_1"}));
    assert!(body_of(&stub, 1)["query"].as_str().unwrap().contains("addProjectV2ItemById"));
    assert_eq!(body_of(&stub, 1)["variables"], json!({"project": "P_1", "content": "PR_1"}));
}

#[test]
fn a_refused_change_names_its_project_and_the_others_still_go_through() {
    let stub = Stub::new(|request, _| {
        if request.body.as_deref().is_some_and(|body| String::from_utf8_lossy(body).contains("P_BAD")) {
            ok(
                r#"{"data":{"addProjectV2ItemById":null},"errors":[{"message":"Resource not accessible by personal access token"}]}"#,
            )
        } else {
            ok(r#"{"data":{"addProjectV2ItemById":{"item":{"id":"PVTI_9"}}}}"#)
        }
    });
    let changes = [
        Change::Add { project_id: "P_BAD".into(), title: "Locked".into() },
        Change::Add { project_id: "P_OK".into(), title: "Roadmap".into() },
    ];
    let result = change_projects(&client(&stub), "PR_1", &changes);
    assert_eq!(result, Err(GitHubError::Api("Locked: Resource not accessible by personal access token".into())));
    assert_eq!(stub.requests().len(), 2, "the second one was still made");
}

#[test]
fn a_bad_id_or_an_empty_list_is_refused_before_anything_is_sent() {
    let stub = Stub::new(|_, _| ok("{}"));
    let github = client(&stub);
    assert!(change_projects(&github, "PR_1", &[]).is_err());
    assert!(
        change_projects(&github, "x\"}) { y", &[Change::Add { project_id: "P_1".into(), title: "t".into() }]).is_err()
    );
    assert!(
        change_projects(&github, "PR_1", &[Change::Add { project_id: "P\" 1".into(), title: "t".into() }]).is_err()
    );
    assert!(
        change_projects(
            &github,
            "PR_1",
            &[Change::Remove { project_id: "P_1".into(), item_id: "".into(), title: "t".into() }]
        )
        .is_err()
    );
    assert!(stub.requests().is_empty());
}

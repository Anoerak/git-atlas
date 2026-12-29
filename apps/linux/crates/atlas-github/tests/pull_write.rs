//! The writes to a pull request: the request each one makes, what is refused before anything is sent, and what a refusal says.

mod support;

use atlas_github::GitHubError;
use atlas_github::TransportError;
use atlas_github::pull_actions::{Permission, map_pull_actions};
use atlas_github::pull_detail::Lifecycle;
use atlas_github::pull_write::*;
use serde_json::{Value, json};
use support::{Stub, answer, client, ok};

fn body_of(stub: &Stub, at: usize) -> Value {
    serde_json::from_slice(stub.requests()[at].body.as_deref().expect("a body")).unwrap()
}

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn a_comment_goes_to_the_issue_of_the_pull_request_with_its_text_as_data() {
    let stub = Stub::new(|_, _| answer(201, r#"{"id":1}"#, &[]));
    let text = "line one\n\"quoted\" $(rm -rf /) `x` %s\n";
    add_comment(&client(&stub), "lumen-labs/harbor-api", 421, text).unwrap();
    let request = &stub.requests()[0];
    assert_eq!(
        (request.method.as_str(), request.url.as_str()),
        ("POST", "https://api.github.com/repos/lumen-labs/harbor-api/issues/421/comments")
    );
    assert_eq!(request.header("authorization"), Some("bearer test-token"));
    assert_eq!(body_of(&stub, 0), json!({"body": text}));
    assert_eq!(stub.requests().len(), 1);
}

#[test]
fn nothing_is_sent_for_an_empty_text_a_huge_one_or_a_name_that_is_not_a_repository() {
    let stub = Stub::new(|_, _| ok("{}"));
    let github = client(&stub);
    assert!(add_comment(&github, "o/r", 1, "  \n ").is_err());
    assert!(add_comment(&github, "o/r", 1, &"x".repeat(MAX_TEXT + 1)).is_err());
    for repo in ["o", "o/r/x", "../r", "o/..", "o/r?x=1", "o/r#1", "o/ r", "/r", "o/"] {
        assert!(add_comment(&github, repo, 1, "hi").is_err(), "{repo}");
    }
    assert!(add_comment(&github, "o/r", 0, "hi").is_err());
    assert!(add_comment(&github, "o/r", -3, "hi").is_err());
    assert!(stub.requests().is_empty());
    assert!(add_comment(&github, "o/r", 1, &"x".repeat(MAX_TEXT)).is_ok());
}

#[test]
fn an_edit_sends_only_what_changed_and_may_clear_the_description() {
    let stub = Stub::new(|_, _| ok("{}"));
    let github = client(&stub);
    edit_pull(&github, "o/r", 5, &PullEdit { title: Some("  New title ".into()), ..PullEdit::default() }).unwrap();
    edit_pull(&github, "o/r", 5, &PullEdit { body: Some(String::new()), ..PullEdit::default() }).unwrap();
    edit_pull(&github, "o/r", 5, &PullEdit { state: Some(PullState::Closed), ..PullEdit::default() }).unwrap();
    edit_pull(
        &github,
        "o/r",
        5,
        &PullEdit { state: Some(PullState::Open), title: Some("T".into()), body: Some("B".into()) },
    )
    .unwrap();
    let requests = stub.requests();
    assert!(
        requests
            .iter()
            .all(|request| request.method == "PATCH" && request.url == "https://api.github.com/repos/o/r/pulls/5")
    );
    assert_eq!(body_of(&stub, 0), json!({"title": "New title"}));
    assert_eq!(body_of(&stub, 1), json!({"body": ""}));
    assert_eq!(body_of(&stub, 2), json!({"state": "closed"}));
    assert_eq!(body_of(&stub, 3), json!({"title": "T", "body": "B", "state": "open"}));
    assert!(edit_pull(&github, "o/r", 5, &PullEdit::default()).is_err());
    assert!(edit_pull(&github, "o/r", 5, &PullEdit { title: Some("  ".into()), ..PullEdit::default() }).is_err());
    assert!(
        edit_pull(&github, "o/r", 5, &PullEdit { title: Some("two\nlines".into()), ..PullEdit::default() }).is_err()
    );
    assert!(
        edit_pull(&github, "o/r", 5, &PullEdit { title: Some("x".repeat(MAX_TITLE + 1)), ..PullEdit::default() })
            .is_err()
    );
    assert_eq!(stub.requests().len(), 4);
}

#[test]
fn labels_and_reviewers_are_cleaned_and_sent_to_their_own_addresses() {
    let stub = Stub::new(|_, _| ok("[]"));
    let github = client(&stub);
    add_labels(&github, "o/r", 5, &texts(&[" bug ", "@scope", "bug", "needs review"])).unwrap();
    remove_label(&github, "o/r", 5, "needs review/x").unwrap();
    request_reviewers(&github, "o/r", 5, &texts(&["@mira-k", "priya", "mira-k"])).unwrap();
    remove_reviewers(&github, "o/r", 5, &texts(&["priya"])).unwrap();
    let requests = stub.requests();
    assert_eq!(
        (requests[0].method.as_str(), requests[0].url.as_str()),
        ("POST", "https://api.github.com/repos/o/r/issues/5/labels")
    );
    assert_eq!(body_of(&stub, 0), json!({"labels": ["bug", "@scope", "needs review"]}));
    assert_eq!(
        (requests[1].method.as_str(), requests[1].url.as_str()),
        ("DELETE", "https://api.github.com/repos/o/r/issues/5/labels/needs%20review%2Fx")
    );
    assert!(requests[1].body.is_none());
    assert_eq!(requests[2].url, "https://api.github.com/repos/o/r/pulls/5/requested_reviewers");
    assert_eq!(body_of(&stub, 2), json!({"reviewers": ["mira-k", "priya"]}));
    assert_eq!((requests[3].method.as_str(), body_of(&stub, 3)), ("DELETE", json!({"reviewers": ["priya"]})));
    assert!(add_labels(&github, "o/r", 5, &[]).is_err());
    assert!(add_labels(&github, "o/r", 5, &texts(&["  "])).is_err());
    assert!(request_reviewers(&github, "o/r", 5, &texts(&["a\nb"])).is_err());
    assert_eq!(stub.requests().len(), 4);
}

#[test]
fn a_review_needs_text_unless_it_approves() {
    let stub = Stub::new(|_, _| ok("{}"));
    let github = client(&stub);
    submit_review(&github, "o/r", 9, ReviewEvent::Approve, "").unwrap();
    submit_review(&github, "o/r", 9, ReviewEvent::Approve, "Looks right").unwrap();
    submit_review(&github, "o/r", 9, ReviewEvent::RequestChanges, "Please split this").unwrap();
    assert!(submit_review(&github, "o/r", 9, ReviewEvent::Comment, " ").is_err());
    assert!(submit_review(&github, "o/r", 9, ReviewEvent::RequestChanges, "").is_err());
    assert_eq!(stub.requests()[0].url, "https://api.github.com/repos/o/r/pulls/9/reviews");
    assert_eq!(body_of(&stub, 0), json!({"event": "APPROVE"}));
    assert_eq!(body_of(&stub, 1), json!({"event": "APPROVE", "body": "Looks right"}));
    assert_eq!(body_of(&stub, 2), json!({"event": "REQUEST_CHANGES", "body": "Please split this"}));
    assert_eq!(stub.requests().len(), 3);
}

#[test]
fn a_merge_names_its_method_and_the_head_the_person_saw() {
    let stub = Stub::new(|_, _| {
        answer(200, r#"{"merged":true,"sha":"abc","message":"Pull Request successfully merged"}"#, &[])
    });
    let github = client(&stub);
    let squash = MergeRequest {
        method: MergeMethod::Squash,
        title: Some("Add the budget (#12)".into()),
        message: Some("Body\nof it".into()),
        head: Some("a1b2c3d".into()),
    };
    merge_pull(&github, "o/r", 12, &squash).unwrap();
    merge_pull(
        &github,
        "o/r",
        12,
        &MergeRequest {
            method: MergeMethod::Rebase,
            title: Some("ignored".into()),
            message: Some("ignored".into()),
            head: None,
        },
    )
    .unwrap();
    let requests = stub.requests();
    assert_eq!(
        (requests[0].method.as_str(), requests[0].url.as_str()),
        ("PUT", "https://api.github.com/repos/o/r/pulls/12/merge")
    );
    assert_eq!(
        body_of(&stub, 0),
        json!({"merge_method": "squash", "commit_title": "Add the budget (#12)", "commit_message": "Body\nof it", "sha": "a1b2c3d"})
    );
    assert_eq!(body_of(&stub, 1), json!({"merge_method": "rebase"}));
    let bad_head = MergeRequest {
        method: MergeMethod::Merge,
        title: None,
        message: None,
        head: Some("a\",\"merge_method\":\"x".into()),
    };
    assert!(merge_pull(&github, "o/r", 12, &bad_head).is_err());
    assert_eq!(stub.requests().len(), 2);
}

#[test]
fn a_refused_merge_says_why_in_githubs_words_and_is_not_repeated() {
    for (status, body, said) in [
        (405, r#"{"message":"Pull Request is not mergeable"}"#, "Pull Request is not mergeable (405)"),
        (
            409,
            r#"{"message":"Head branch was modified. Review and try the merge again."}"#,
            "Head branch was modified. Review and try the merge again. (409)",
        ),
        (
            403,
            r#"{"message":"Resource not accessible by personal access token"}"#,
            "Resource not accessible by personal access token (403)",
        ),
        (404, r#"{"message":"Not Found"}"#, "Not Found (404)"),
    ] {
        let stub = Stub::new(move |_, _| answer(status, body, &[]));
        let request = MergeRequest { method: MergeMethod::Merge, title: None, message: None, head: None };
        assert_eq!(merge_pull(&client(&stub), "o/r", 3, &request), Err(GitHubError::Api(said.into())));
        assert_eq!(stub.requests().len(), 1, "{status}");
    }
    let stub = Stub::new(|_, _| answer(200, r#"{"merged":false,"message":"Base branch was modified"}"#, &[]));
    let request = MergeRequest { method: MergeMethod::Merge, title: None, message: None, head: None };
    assert_eq!(
        merge_pull(&client(&stub), "o/r", 3, &request),
        Err(GitHubError::Api("Base branch was modified".into()))
    );
    let stub = Stub::new(|_, _| answer(502, "", &[]));
    assert!(matches!(merge_pull(&client(&stub), "o/r", 3, &request), Err(GitHubError::Network(_))));
    assert_eq!(stub.requests().len(), 1);
    let stub = Stub::new(|_, _| answer(401, r#"{"message":"Bad credentials"}"#, &[]));
    assert_eq!(merge_pull(&client(&stub), "o/r", 3, &request), Err(GitHubError::Rejected));
}

#[test]
fn a_mutation_names_its_object_and_a_refusal_reads_as_a_sentence() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"convertPullRequestToDraft":{"pullRequest":{"id":"PR_1"}},"markPullRequestReadyForReview":{"pullRequest":{"id":"PR_1"}}}}"#,
        )
    });
    set_draft(&client(&stub), "PR_1", true).unwrap();
    let body = body_of(&stub, 0);
    assert!(body["query"].as_str().unwrap().contains("convertPullRequestToDraft"));
    assert_eq!(body["variables"], json!({"id": "PR_1"}));
    set_draft(&client(&stub), "PR_1", false).unwrap();
    assert!(body_of(&stub, 1)["query"].as_str().unwrap().contains("markPullRequestReadyForReview"));

    let stub = Stub::new(|_, _| {
        ok(r#"{"data":{"resolveReviewThread":null},"errors":[{"message":"Resource not accessible by integration"}]}"#)
    });
    assert_eq!(
        resolve_thread(&client(&stub), "PRRT_1", true),
        Err(GitHubError::Api("Resource not accessible by integration".into()))
    );
    let stub =
        Stub::new(|_, _| ok(r#"{"errors":[{"message":"Could not resolve to a node with the global id of 'x'"}]}"#));
    assert_eq!(
        reply_in_thread(&client(&stub), "PRRT_1", "hi"),
        Err(GitHubError::Api("Could not resolve to a node with the global id of 'x'".into()))
    );
    assert!(reply_in_thread(&client(&stub), "PRRT_1", "  ").is_err());
    assert!(resolve_thread(&client(&stub), "x\"}) { y", false).is_err());
    assert!(set_draft(&client(&stub), "", true).is_err());
    assert_eq!(stub.requests().len(), 1);
}

#[test]
fn a_mutation_is_tried_once_even_when_the_connection_fails() {
    let stub = Stub::new(|_, _| Err(TransportError::Failed("connection reset".into())));
    let result = reply_in_thread(&client(&stub), "PRRT_1", "hi");
    assert!(matches!(result, Err(GitHubError::Network(_))), "{result:?}");
    assert_eq!(stub.requests().len(), 1);
    let stub = Stub::new(|_, _| answer(502, "", &[]));
    assert!(set_auto_merge(&client(&stub), "PR_1", None).is_err());
    assert_eq!(stub.requests().len(), 1);
}

#[test]
fn auto_merge_carries_its_method_and_drops_a_message_a_rebase_does_not_have() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"enablePullRequestAutoMerge":{"pullRequest":{"id":"PR_1"}},"disablePullRequestAutoMerge":{"pullRequest":{"id":"PR_1"}}}}"#,
        )
    });
    let github = client(&stub);
    set_auto_merge(&github, "PR_1", Some((MergeMethod::Squash, Some("Title (#1)".into()), Some("Body".into()))))
        .unwrap();
    set_auto_merge(&github, "PR_1", Some((MergeMethod::Rebase, Some("Title".into()), Some("Body".into())))).unwrap();
    set_auto_merge(&github, "PR_1", None).unwrap();
    assert_eq!(
        body_of(&stub, 0)["variables"],
        json!({"id": "PR_1", "method": "SQUASH", "title": "Title (#1)", "body": "Body"})
    );
    assert_eq!(body_of(&stub, 1)["variables"], json!({"id": "PR_1", "method": "REBASE", "title": null, "body": null}));
    assert!(body_of(&stub, 2)["query"].as_str().unwrap().contains("disablePullRequestAutoMerge"));
}

fn repository() -> Value {
    json!({
        "mergeCommitAllowed": true, "squashMergeAllowed": true, "rebaseMergeAllowed": false, "autoMergeAllowed": true, "deleteBranchOnMerge": true,
        "viewerPermission": "WRITE",
        "labels": {"nodes": [{"name": "bug", "color": "d73a4a", "description": "Something is broken"}, {"name": "", "color": "fff"}, {"name": "ui", "color": null, "description": null}]},
        "pullRequest": {
            "id": "PR_kwDO1", "state": "OPEN", "isDraft": false, "title": "Add the retry budget", "body": "## Why\n\n- one\n", "headRefOid": "a1b2c3d",
            "viewerCanUpdate": true, "viewerCanEnableAutoMerge": true, "viewerCanDisableAutoMerge": false, "viewerCanMergeAsAdmin": false,
            "autoMergeRequest": {"mergeMethod": "SQUASH"},
            "reviewRequests": {"nodes": [{"requestedReviewer": {"__typename": "User", "login": "priya"}}, {"requestedReviewer": {"__typename": "Team"}}]},
            "reviewThreads": {"nodes": [{"id": "PRRT_1", "viewerCanResolve": true, "viewerCanUnresolve": false}, {"id": "PRRT_2", "viewerCanResolve": false, "viewerCanUnresolve": true}]}
        }
    })
}

#[test]
fn what_the_person_may_do_is_read_from_githubs_flags() {
    let actions = map_pull_actions(&repository()).unwrap();
    assert_eq!(
        (actions.node_id.as_str(), actions.lifecycle, actions.is_draft, actions.head_oid.as_str()),
        ("PR_kwDO1", Lifecycle::Open, false, "a1b2c3d")
    );
    assert_eq!(actions.methods, [MergeMethod::Merge, MergeMethod::Squash]);
    assert!(actions.can_merge() && actions.can_update && actions.can_enable_auto_merge && actions.can_edit_labels());
    assert!(!actions.can_disable_auto_merge && !actions.can_merge_as_admin);
    assert_eq!(actions.auto_merge, Some(MergeMethod::Squash));
    assert_eq!(actions.reviewers, ["priya"]);
    assert_eq!(actions.repo_labels.iter().map(|label| label.label.name.as_str()).collect::<Vec<_>>(), ["bug", "ui"]);
    assert_eq!(actions.repo_labels[0].description, "Something is broken");
    assert_eq!(actions.permission, Permission::Write);
    assert!(
        actions.thread("PRRT_1").unwrap().can_resolve
            && actions.thread("PRRT_2").unwrap().can_unresolve
            && actions.thread("none").is_none()
    );
    assert!(actions.delete_branch_on_merge);
    assert_eq!((actions.title.as_str(), actions.body.as_str()), ("Add the retry budget", "## Why\n\n- one\n"));
}

#[test]
fn a_missing_flag_reads_as_not_allowed_and_a_missing_id_as_nothing_to_do() {
    let mut repo = repository();
    repo["autoMergeAllowed"] = json!(false);
    repo["viewerPermission"] = json!("READ");
    repo["pullRequest"]["state"] = json!("MERGED");
    let actions = map_pull_actions(&repo).unwrap();
    assert!(!actions.can_enable_auto_merge, "the repository does not allow it");
    assert!(!actions.can_merge() && !actions.can_edit_labels());
    let mut draft = repository();
    draft["pullRequest"]["isDraft"] = json!(true);
    assert!(!map_pull_actions(&draft).unwrap().can_merge());
    let mut triage = repository();
    triage["viewerPermission"] = json!("TRIAGE");
    let triage = map_pull_actions(&triage).unwrap();
    assert!(triage.can_edit_labels() && !triage.can_merge());
    let none = map_pull_actions(&json!({"pullRequest": {"id": "x"}})).unwrap();
    assert!(!none.can_merge() && !none.can_update && none.methods.is_empty() && none.permission == Permission::None);
    assert!(map_pull_actions(&json!({"pullRequest": {"title": "a conversation, not this"}})).is_none());
    assert!(map_pull_actions(&json!({"pullRequest": null})).is_none());
}

#[test]
fn a_comment_is_edited_or_deleted_by_the_call_of_its_own_kind() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"updateIssueComment":{"issueComment":{"id":"IC_1"}},"updatePullRequestReviewComment":{"pullRequestReviewComment":{"id":"RC_1"}},"deleteIssueComment":{"clientMutationId":null},"deletePullRequestReviewComment":{"clientMutationId":null}}}"#,
        )
    });
    let github = client(&stub);
    edit_comment(&github, "IC_1", CommentKind::Issue, "new \"text\"").unwrap();
    edit_comment(&github, "RC_1", CommentKind::Review, "other").unwrap();
    delete_comment(&github, "IC_1", CommentKind::Issue).unwrap();
    delete_comment(&github, "RC_1", CommentKind::Review).unwrap();
    let queries: Vec<String> = (0..4).map(|at| body_of(&stub, at)["query"].as_str().unwrap().to_string()).collect();
    assert!(queries[0].contains("updateIssueComment") && queries[1].contains("updatePullRequestReviewComment"));
    assert!(queries[2].contains("deleteIssueComment") && queries[3].contains("deletePullRequestReviewComment"));
    assert_eq!(body_of(&stub, 0)["variables"], json!({"id": "IC_1", "body": "new \"text\""}));
    assert_eq!(body_of(&stub, 3)["variables"], json!({"id": "RC_1"}));
    // The text is data in the variables and never in the query.
    assert!(!queries[0].contains("new"));
    assert!(edit_comment(&github, "IC_1", CommentKind::Issue, "  ").is_err());
    assert!(edit_comment(&github, "x\"}) { y", CommentKind::Issue, "hi").is_err());
    assert!(delete_comment(&github, "", CommentKind::Review).is_err());
    assert_eq!(stub.requests().len(), 4);
}

#[test]
fn a_reaction_is_given_and_taken_back_with_the_name_github_uses() {
    let stub = Stub::new(|_, _| {
        ok(
            r#"{"data":{"addReaction":{"reaction":{"content":"ROCKET"}},"removeReaction":{"reaction":{"content":"ROCKET"}}}}"#,
        )
    });
    let github = client(&stub);
    set_reaction(&github, "IC_1", ReactionKind::Rocket, true).unwrap();
    set_reaction(&github, "IC_1", ReactionKind::ThumbsUp, false).unwrap();
    assert!(body_of(&stub, 0)["query"].as_str().unwrap().contains("addReaction"));
    assert_eq!(body_of(&stub, 0)["variables"], json!({"id": "IC_1", "content": "ROCKET"}));
    assert!(body_of(&stub, 1)["query"].as_str().unwrap().contains("removeReaction"));
    assert_eq!(body_of(&stub, 1)["variables"]["content"], json!("THUMBS_UP"));
    assert!(set_reaction(&github, "", ReactionKind::Eyes, true).is_err());
    for kind in ReactionKind::ALL {
        assert_eq!(ReactionKind::from_graphql(kind.graphql()), Some(kind));
        assert!(!kind.emoji().is_empty() && !kind.label().is_empty());
    }
    assert_eq!(ReactionKind::from_graphql("PARTY"), None);
}

#[test]
fn assignees_and_the_milestone_go_to_the_issue_of_the_pull_request() {
    let stub = Stub::new(|_, _| ok("{}"));
    let github = client(&stub);
    add_assignees(&github, "o/r", 5, &texts(&["@mira-k", "priya", "mira-k"])).unwrap();
    remove_assignees(&github, "o/r", 5, &texts(&["priya"])).unwrap();
    set_milestone(&github, "o/r", 5, Some(3)).unwrap();
    set_milestone(&github, "o/r", 5, None).unwrap();
    let requests = stub.requests();
    assert_eq!(
        (requests[0].method.as_str(), requests[0].url.as_str()),
        ("POST", "https://api.github.com/repos/o/r/issues/5/assignees")
    );
    assert_eq!(body_of(&stub, 0), json!({"assignees": ["mira-k", "priya"]}));
    assert_eq!(
        (requests[1].method.as_str(), requests[1].url.as_str()),
        ("DELETE", "https://api.github.com/repos/o/r/issues/5/assignees")
    );
    assert_eq!(body_of(&stub, 1), json!({"assignees": ["priya"]}));
    assert_eq!(
        (requests[2].method.as_str(), requests[2].url.as_str()),
        ("PATCH", "https://api.github.com/repos/o/r/issues/5")
    );
    assert_eq!(body_of(&stub, 2), json!({"milestone": 3}));
    assert_eq!(body_of(&stub, 3), json!({"milestone": null}));
    assert!(add_assignees(&github, "o/r", 5, &[]).is_err());
    assert!(set_milestone(&github, "o/r", 5, Some(0)).is_err());
    assert!(set_milestone(&github, "o/r", 0, Some(1)).is_err());
    assert_eq!(stub.requests().len(), 4);
}

#[test]
fn a_new_pull_request_is_checked_before_it_is_sent_and_answers_with_its_number() {
    let stub = Stub::new(|_, _| {
        answer(201, r#"{"number":77,"html_url":"https://github.com/o/r/pull/77","node_id":"PR_77"}"#, &[])
    });
    let github = client(&stub);
    let new = NewPull {
        title: "  Add the thing ".into(),
        body: "Why.\n\n\"quoted\" $(x)".into(),
        head: "feature/x".into(),
        base: "main".into(),
        draft: true,
    };
    let made = create_pull(&github, "o/r", &new).unwrap();
    assert_eq!(made, CreatedPull { number: 77, url: "https://github.com/o/r/pull/77".into(), node_id: "PR_77".into() });
    let request = &stub.requests()[0];
    assert_eq!((request.method.as_str(), request.url.as_str()), ("POST", "https://api.github.com/repos/o/r/pulls"));
    assert_eq!(
        body_of(&stub, 0),
        json!({"title": "Add the thing", "body": "Why.\n\n\"quoted\" $(x)", "head": "feature/x", "base": "main", "draft": true})
    );
    for (head, base) in [
        ("feature/x", "feature/x"),
        ("-x", "main"),
        ("a b", "main"),
        ("a..b", "main"),
        ("x.lock", "main"),
        ("main", "ref@{1}"),
        ("", "main"),
        ("a/", "main"),
    ] {
        let bad = NewPull { head: head.into(), base: base.into(), ..new.clone() };
        assert!(create_pull(&github, "o/r", &bad).is_err(), "{head} {base}");
    }
    assert!(create_pull(&github, "o/r", &NewPull { title: "  ".into(), ..new.clone() }).is_err());
    assert!(create_pull(&github, "o/r", &NewPull { body: "x".repeat(MAX_TEXT + 1), ..new.clone() }).is_err());
    assert!(create_pull(&github, "o", &new).is_err());
    assert_eq!(stub.requests().len(), 1);
    // An answer without a number is not a success.
    let stub = Stub::new(|_, _| answer(201, "{}", &[]));
    assert!(create_pull(&client(&stub), "o/r", &new).is_err());
    // GitHub's own sentence comes back when the branch is not on the remote.
    let stub = Stub::new(|_, _| {
        answer(
            422,
            r#"{"message":"Validation Failed","errors":[{"message":"No commits between main and feature/x"}]}"#,
            &[],
        )
    });
    assert!(create_pull(&client(&stub), "o/r", &new).is_err());
}

#[test]
fn the_actions_read_who_may_do_what_to_each_comment_and_the_reactions_on_it() {
    let repository = json!({
        "viewerPermission": "TRIAGE", "assignableUsers": {"nodes": [{"login": "mira-k", "name": "Mira"}, {"login": "", "name": "x"}]},
        "milestones": {"nodes": [{"number": 4, "title": "v2"}, {"number": 0, "title": "bad"}]},
        "pullRequest": {
            "id": "PR_1", "state": "OPEN", "viewerCanReact": true, "reactionGroups": [{"content": "ROCKET", "viewerHasReacted": true, "reactors": {"totalCount": 2}}, {"content": "EYES", "viewerHasReacted": false, "reactors": {"totalCount": 0}}],
            "milestone": {"number": 4, "title": "v2"}, "assignees": {"nodes": [{"login": "priya"}]},
            "comments": {"nodes": [{"id": "IC_1", "body": "mine", "viewerCanUpdate": true, "viewerCanDelete": true, "viewerCanReact": true, "reactionGroups": [{"content": "HEART", "viewerHasReacted": false, "reactors": {"totalCount": 1}}]}]},
            "reviewThreads": {"nodes": [{"id": "T1", "comments": {"nodes": [{"id": "RC_1", "body": "theirs", "viewerCanUpdate": false, "viewerCanDelete": false, "viewerCanReact": true, "reactionGroups": []}]}}]}
        }
    });
    let actions = map_pull_actions(&repository).unwrap();
    assert_eq!(actions.permission, Permission::Triage);
    assert!(actions.can_triage() && actions.can_react);
    assert_eq!(actions.assignees, texts(&["priya"]));
    assert_eq!(
        actions.milestone.as_ref().map(|milestone| (milestone.number, milestone.title.as_str())),
        Some((4, "v2"))
    );
    assert_eq!(actions.assignable.len(), 1, "a person with no login is left out");
    assert_eq!(actions.milestones.len(), 1, "a milestone with no number is left out");
    // A group with nobody in it is not a reaction.
    assert_eq!(actions.reactions.len(), 1);
    assert_eq!(
        (actions.reactions[0].kind, actions.reactions[0].count, actions.reactions[0].mine),
        (ReactionKind::Rocket, 2, true)
    );
    let mine = actions.comment("IC_1").unwrap();
    assert!(mine.can_update && mine.can_delete && mine.can_react);
    assert_eq!((mine.body.as_str(), mine.reactions.len()), ("mine", 1));
    let theirs = actions.comment("RC_1").unwrap();
    assert!(!theirs.can_update && !theirs.can_delete && theirs.can_react, "a comment in a review thread is found too");
    assert!(actions.comment("nope").is_none());
    // Nothing known reads as not allowed.
    let bare = map_pull_actions(&json!({"pullRequest": {"id": "PR_2", "state": "OPEN"}})).unwrap();
    assert!(!bare.can_triage() && !bare.can_react && bare.comments.is_empty() && bare.milestone.is_none());
}

#[test]
fn the_choices_for_a_new_pull_request_come_from_the_repository() {
    use atlas_github::repo_choices::map_repo_choices;
    let repository = json!({"viewerPermission": "READ", "defaultBranchRef": {"name": "main"}, "labels": {"nodes": [{"name": "bug", "color": "d73a4a", "description": "Broken"}]},
        "milestones": {"nodes": [{"number": 2, "title": "v1"}]}, "assignableUsers": {"nodes": [{"login": "mira-k"}]}});
    let choices = map_repo_choices(&repository).unwrap();
    assert_eq!(choices.default_branch, "main");
    assert!(!choices.can_triage(), "read access opens a pull request and sets nothing else");
    assert_eq!((choices.labels.len(), choices.milestones.len(), choices.assignable.len()), (1, 1, 1));
    assert!(map_repo_choices(&json!(null)).is_none());
    assert_eq!(map_repo_choices(&json!({})).unwrap().default_branch, "");
}

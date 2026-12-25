//! What can be written to a pull request: a comment, its title and description, labels, reviewers, a review, a merge, draft or ready,
//! auto-merge and the threads of a review. Each call is made once (a repeat after a lost answer could post twice), and a refusal
//! comes back as GitHub's own sentence. The text a person typed goes in the JSON body as data and nowhere else.

use serde_json::{Value, json};

use crate::client::Client;
use crate::error::GitHubError;
use crate::fetch_notifications::escaped;
use crate::hosts::service;

/// Our own bound on any text sent, so a pasted file is refused here and not by a round trip.
pub const MAX_TEXT: usize = 65_536;
pub const MAX_TITLE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

impl MergeMethod {
    pub const ALL: [MergeMethod; 3] = [MergeMethod::Merge, MergeMethod::Squash, MergeMethod::Rebase];

    pub fn rest(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Squash => "squash",
            Self::Rebase => "rebase",
        }
    }

    pub fn graphql(self) -> &'static str {
        match self {
            Self::Merge => "MERGE",
            Self::Squash => "SQUASH",
            Self::Rebase => "REBASE",
        }
    }

    pub fn from_graphql(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.graphql() == text)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Merge => "Create a merge commit",
            Self::Squash => "Squash and merge",
            Self::Rebase => "Rebase and merge",
        }
    }

    /// Rebase keeps the commits as they are, so it has no message of its own to write.
    pub fn has_message(self) -> bool {
        self != Self::Rebase
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewEvent {
    Comment,
    Approve,
    RequestChanges,
}

impl ReviewEvent {
    pub const ALL: [ReviewEvent; 3] = [ReviewEvent::Comment, ReviewEvent::Approve, ReviewEvent::RequestChanges];

    fn rest(self) -> &'static str {
        match self {
            Self::Comment => "COMMENT",
            Self::Approve => "APPROVE",
            Self::RequestChanges => "REQUEST_CHANGES",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Comment => "Comment",
            Self::Approve => "Approve",
            Self::RequestChanges => "Request changes",
        }
    }

    /// GitHub refuses a comment or a change request with no text; an approval may go without.
    pub fn needs_text(self) -> bool {
        self != Self::Approve
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullState {
    Open,
    Closed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PullEdit {
    pub title: Option<String>,
    pub body: Option<String>,
    pub state: Option<PullState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequest {
    pub method: MergeMethod,
    pub title: Option<String>,
    pub message: Option<String>,
    /// The head the person looked at: GitHub refuses the merge if a push moved it since.
    pub head: Option<String>,
}

fn refused(text: &str) -> GitHubError {
    GitHubError::Api(text.to_string())
}

fn name_ok(text: &str) -> bool {
    !text.is_empty() && text.len() <= 100 && text != "." && text != ".." && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
}

/// `owner/name` of a pull request's repository, checked so that nothing but a name reaches the address.
fn repo_path(repo: &str, number: i64) -> Result<String, GitHubError> {
    match repo.split_once('/') {
        Some((owner, name)) if name_ok(owner) && name_ok(name) && number > 0 => Ok(format!("/repos/{owner}/{name}")),
        _ => Err(refused("That is not a pull request of a repository.")),
    }
}

fn text_of(text: &str, what: &str) -> Result<String, GitHubError> {
    if text.trim().is_empty() {
        return Err(GitHubError::Api(format!("The {what} is empty.")));
    }
    if text.chars().count() > MAX_TEXT {
        return Err(GitHubError::Api(format!("The {what} is longer than {MAX_TEXT} characters.")));
    }
    Ok(text.to_string())
}

fn title_of(text: &str) -> Result<String, GitHubError> {
    let title = text.trim();
    if title.is_empty() {
        return Err(refused("The title is empty."));
    }
    if title.chars().count() > MAX_TITLE || title.chars().any(char::is_control) {
        return Err(GitHubError::Api(format!("The title is longer than {MAX_TITLE} characters or has more than one line.")));
    }
    Ok(title.to_string())
}

/// Names as typed: trimmed, and with the `@` of a mention taken off a person's name, since GitHub wants the login.
fn names_of(names: &[String], what: &str, mention: bool) -> Result<Vec<String>, GitHubError> {
    let mut out: Vec<String> = Vec::new();
    for name in names.iter().map(|name| if mention { name.trim().trim_start_matches('@') } else { name.trim() }) {
        if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
            return Err(GitHubError::Api(format!("A {what} is not a name {} accepts.", service())));
        }
        if !out.iter().any(|known| known == name) {
            out.push(name.to_string());
        }
    }
    if out.is_empty() {
        return Err(GitHubError::Api(format!("No {what} was given.")));
    }
    Ok(out)
}

fn node_ok(id: &str) -> Result<&str, GitHubError> {
    if !id.is_empty() && id.len() <= 200 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'=')) {
        Ok(id)
    } else {
        Err(refused(&format!("{} did not give an id for this.", service())))
    }
}

pub fn add_comment(client: &Client, repo: &str, number: i64, text: &str) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/comments", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"body": text_of(text, "comment")?}))).map(|_| ())
}

pub fn edit_pull(client: &Client, repo: &str, number: i64, edit: &PullEdit) -> Result<(), GitHubError> {
    let mut body = serde_json::Map::new();
    if let Some(title) = &edit.title {
        body.insert("title".into(), json!(title_of(title)?));
    }
    if let Some(text) = &edit.body {
        // An empty description is allowed: it clears it.
        if text.chars().count() > MAX_TEXT {
            return Err(GitHubError::Api(format!("The description is longer than {MAX_TEXT} characters.")));
        }
        body.insert("body".into(), json!(text));
    }
    if let Some(state) = edit.state {
        body.insert("state".into(), json!(if state == PullState::Open { "open" } else { "closed" }));
    }
    if body.is_empty() {
        return Err(refused("Nothing was changed."));
    }
    let url = client.resolve(&format!("{}/pulls/{number}", repo_path(repo, number)?));
    client.rest_write("PATCH", &url, Some(&Value::Object(body))).map(|_| ())
}

pub fn add_labels(client: &Client, repo: &str, number: i64, labels: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/labels", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"labels": names_of(labels, "label", false)?}))).map(|_| ())
}

pub fn remove_label(client: &Client, repo: &str, number: i64, label: &str) -> Result<(), GitHubError> {
    let label = names_of(&[label.to_string()], "label", false)?.remove(0);
    let url = client.resolve(&format!("{}/issues/{number}/labels/{}", repo_path(repo, number)?, escaped(&label)));
    client.rest_write("DELETE", &url, None).map(|_| ())
}

pub fn request_reviewers(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/pulls/{number}/requested_reviewers", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"reviewers": names_of(logins, "reviewer", true)?}))).map(|_| ())
}

pub fn remove_reviewers(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/pulls/{number}/requested_reviewers", repo_path(repo, number)?));
    client.rest_write("DELETE", &url, Some(&json!({"reviewers": names_of(logins, "reviewer", true)?}))).map(|_| ())
}

pub fn submit_review(client: &Client, repo: &str, number: i64, event: ReviewEvent, text: &str) -> Result<(), GitHubError> {
    let mut body = json!({"event": event.rest()});
    if event.needs_text() || !text.trim().is_empty() {
        body["body"] = json!(text_of(text, "review")?);
    }
    let url = client.resolve(&format!("{}/pulls/{number}/reviews", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&body)).map(|_| ())
}

pub fn merge_pull(client: &Client, repo: &str, number: i64, request: &MergeRequest) -> Result<(), GitHubError> {
    let mut body = json!({"merge_method": request.method.rest()});
    if request.method.has_message() {
        if let Some(title) = &request.title {
            body["commit_title"] = json!(title_of(title)?);
        }
        if let Some(message) = &request.message {
            if message.chars().count() > MAX_TEXT {
                return Err(GitHubError::Api(format!("The message is longer than {MAX_TEXT} characters.")));
            }
            body["commit_message"] = json!(message);
        }
    }
    if let Some(head) = request.head.as_deref().filter(|head| !head.is_empty()) {
        body["sha"] = json!(node_ok(head)?);
    }
    let url = client.resolve(&format!("{}/pulls/{number}/merge", repo_path(repo, number)?));
    let answer = client.rest_write("PUT", &url, Some(&body))?;
    // A 200 that says it did not merge is a refusal too.
    if answer["merged"].as_bool() == Some(false) {
        return Err(GitHubError::Api(answer["message"].as_str().map_or_else(|| format!("{} did not merge the pull request", service()), str::to_string)));
    }
    Ok(())
}

const READY: &str = "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { pullRequest { id } } }";
const DRAFT: &str = "mutation($id: ID!) { convertPullRequestToDraft(input: {pullRequestId: $id}) { pullRequest { id } } }";
const AUTO_ON: &str = "mutation($id: ID!, $method: PullRequestMergeMethod!, $title: String, $body: String) { enablePullRequestAutoMerge(input: {pullRequestId: $id, mergeMethod: $method, commitHeadline: $title, commitBody: $body}) { pullRequest { id } } }";
const AUTO_OFF: &str = "mutation($id: ID!) { disablePullRequestAutoMerge(input: {pullRequestId: $id}) { pullRequest { id } } }";
const RESOLVE: &str = "mutation($id: ID!) { resolveReviewThread(input: {threadId: $id}) { thread { id } } }";
const UNRESOLVE: &str = "mutation($id: ID!) { unresolveReviewThread(input: {threadId: $id}) { thread { id } } }";
const REPLY: &str = "mutation($id: ID!, $body: String!) { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: $id, body: $body}) { comment { id } } }";

/// Runs one mutation and requires its payload: GraphQL answers 200 with `errors` when it refuses.
fn mutate(client: &Client, document: &str, name: &str, variables: Value) -> Result<(), GitHubError> {
    let response = client.graphql_write(document, variables)?;
    if response.data[name].is_object() {
        return Ok(());
    }
    Err(GitHubError::Api(response.warnings.first().cloned().unwrap_or_else(|| format!("{} did not do it", service()))))
}

pub fn set_draft(client: &Client, node_id: &str, draft: bool) -> Result<(), GitHubError> {
    let (document, name) = if draft { (DRAFT, "convertPullRequestToDraft") } else { (READY, "markPullRequestReadyForReview") };
    mutate(client, document, name, json!({"id": node_ok(node_id)?}))
}

/// `Some` turns auto-merge on with that method and message; `None` turns it off.
pub fn set_auto_merge(client: &Client, node_id: &str, on: Option<(MergeMethod, Option<String>, Option<String>)>) -> Result<(), GitHubError> {
    let id = node_ok(node_id)?;
    match on {
        None => mutate(client, AUTO_OFF, "disablePullRequestAutoMerge", json!({"id": id})),
        Some((method, title, body)) => {
            let (title, body) = if method.has_message() { (title.map(|text| title_of(&text)).transpose()?, body) } else { (None, None) };
            mutate(client, AUTO_ON, "enablePullRequestAutoMerge", json!({"id": id, "method": method.graphql(), "title": title, "body": body}))
        }
    }
}

pub fn resolve_thread(client: &Client, thread_id: &str, resolve: bool) -> Result<(), GitHubError> {
    let (document, name) = if resolve { (RESOLVE, "resolveReviewThread") } else { (UNRESOLVE, "unresolveReviewThread") };
    mutate(client, document, name, json!({"id": node_ok(thread_id)?}))
}

pub fn reply_in_thread(client: &Client, thread_id: &str, text: &str) -> Result<(), GitHubError> {
    mutate(client, REPLY, "addPullRequestReviewThreadReply", json!({"id": node_ok(thread_id)?, "body": text_of(text, "reply")?}))
}

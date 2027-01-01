//! What can be written to a pull request: a comment, its title and description, labels, reviewers, assignees, a milestone, reactions,
//! a review, a merge, draft or ready, auto-merge and the threads of a review, and the opening of a new one. Each call is made once (a repeat after a lost answer could post twice), and a refusal
//! comes back as GitHub's own sentence. The text a person typed goes in the JSON body as data and nowhere else.

use atlas_core::text::{n_, tl};
use atlas_core::tlf;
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
            Self::Merge => n_("Create a merge commit"),
            Self::Squash => n_("Squash and merge"),
            Self::Rebase => n_("Rebase and merge"),
        }
    }

    /// A whole sentence for each: the name of a method does not slot into every language.
    pub fn auto_merge_text(self) -> &'static str {
        match self {
            Self::Merge => n_("Auto-merge is on: Create a merge commit"),
            Self::Squash => n_("Auto-merge is on: Squash and merge"),
            Self::Rebase => n_("Auto-merge is on: Rebase and merge"),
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
            Self::Comment => n_("Comment"),
            Self::Approve => n_("Approve"),
            Self::RequestChanges => n_("Request changes"),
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

pub(crate) fn refused(text: &str) -> GitHubError {
    GitHubError::Api(text.to_string())
}

fn name_ok(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 100
        && text != "."
        && text != ".."
        && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
}

/// `owner/name` of a repository, checked so that nothing but a name reaches the address.
pub(crate) fn repo_root(repo: &str) -> Option<String> {
    match repo.split_once('/') {
        Some((owner, name)) if name_ok(owner) && name_ok(name) => Some(format!("/repos/{owner}/{name}")),
        _ => None,
    }
}

/// The same for a pull request, which also has a number.
fn repo_path(repo: &str, number: i64) -> Result<String, GitHubError> {
    repo_root(repo).filter(|_| number > 0).ok_or_else(|| refused(&tl("That is not a pull request of a repository.")))
}

/// What a written text is, for the sentence that refuses it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Written {
    Comment,
    Review,
    Reply,
    Report,
}

impl Written {
    fn empty(self) -> String {
        match self {
            Self::Comment => tl("The comment is empty."),
            Self::Review => tl("The review is empty."),
            Self::Reply => tl("The reply is empty."),
            Self::Report => tl("The report is empty."),
        }
    }

    fn too_long(self) -> String {
        match self {
            Self::Comment => tlf!("The comment is longer than {max} characters.", max = MAX_TEXT),
            Self::Review => tlf!("The review is longer than {max} characters.", max = MAX_TEXT),
            Self::Reply => tlf!("The reply is longer than {max} characters.", max = MAX_TEXT),
            Self::Report => tlf!("The report is longer than {max} characters.", max = MAX_TEXT),
        }
    }
}

pub(crate) fn text_of(text: &str, what: Written) -> Result<String, GitHubError> {
    if text.trim().is_empty() {
        return Err(GitHubError::Api(what.empty()));
    }
    if text.chars().count() > MAX_TEXT {
        return Err(GitHubError::Api(what.too_long()));
    }
    Ok(text.to_string())
}

pub(crate) fn title_of(text: &str) -> Result<String, GitHubError> {
    let title = text.trim();
    if title.is_empty() {
        return Err(refused(&tl("The title is empty.")));
    }
    if title.chars().count() > MAX_TITLE || title.chars().any(char::is_control) {
        return Err(GitHubError::Api(tlf!(
            "The title is longer than {max} characters or has more than one line.",
            max = MAX_TITLE
        )));
    }
    Ok(title.to_string())
}

/// What a list of names holds, for the sentence that refuses it.
#[derive(Debug, Clone, Copy)]
enum Named {
    Label,
    Reviewer,
    Assignee,
}

impl Named {
    fn refused(self) -> String {
        let service = service();
        match self {
            Self::Label => tlf!("A label is not a name {service} accepts.", service = service),
            Self::Reviewer => tlf!("A reviewer is not a name {service} accepts.", service = service),
            Self::Assignee => tlf!("An assignee is not a name {service} accepts.", service = service),
        }
    }

    fn missing(self) -> String {
        match self {
            Self::Label => tl("No label was given."),
            Self::Reviewer => tl("No reviewer was given."),
            Self::Assignee => tl("No assignee was given."),
        }
    }
}

/// Names as typed: trimmed, and with the `@` of a mention taken off a person's name, since GitHub wants the login.
fn names_of(names: &[String], what: Named, mention: bool) -> Result<Vec<String>, GitHubError> {
    let mut out: Vec<String> = Vec::new();
    for name in names.iter().map(|name| if mention { name.trim().trim_start_matches('@') } else { name.trim() }) {
        if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
            return Err(GitHubError::Api(what.refused()));
        }
        if !out.iter().any(|known| known == name) {
            out.push(name.to_string());
        }
    }
    if out.is_empty() {
        return Err(GitHubError::Api(what.missing()));
    }
    Ok(out)
}

pub(crate) fn node_ok(id: &str) -> Result<&str, GitHubError> {
    if !id.is_empty()
        && id.len() <= 200
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'='))
    {
        Ok(id)
    } else {
        Err(refused(&tlf!("{service} did not give an id for this.", service = service())))
    }
}

pub fn add_comment(client: &Client, repo: &str, number: i64, text: &str) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/comments", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"body": text_of(text, Written::Comment)?}))).map(|_| ())
}

pub fn edit_pull(client: &Client, repo: &str, number: i64, edit: &PullEdit) -> Result<(), GitHubError> {
    let mut body = serde_json::Map::new();
    if let Some(title) = &edit.title {
        body.insert("title".into(), json!(title_of(title)?));
    }
    if let Some(text) = &edit.body {
        // An empty description is allowed: it clears it.
        if text.chars().count() > MAX_TEXT {
            return Err(GitHubError::Api(tlf!("The description is longer than {max} characters.", max = MAX_TEXT)));
        }
        body.insert("body".into(), json!(text));
    }
    if let Some(state) = edit.state {
        body.insert("state".into(), json!(if state == PullState::Open { "open" } else { "closed" }));
    }
    if body.is_empty() {
        return Err(refused(&tl("Nothing was changed.")));
    }
    let url = client.resolve(&format!("{}/pulls/{number}", repo_path(repo, number)?));
    client.rest_write("PATCH", &url, Some(&Value::Object(body))).map(|_| ())
}

pub fn add_labels(client: &Client, repo: &str, number: i64, labels: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/labels", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"labels": names_of(labels, Named::Label, false)?}))).map(|_| ())
}

pub fn remove_label(client: &Client, repo: &str, number: i64, label: &str) -> Result<(), GitHubError> {
    let label = names_of(&[label.to_string()], Named::Label, false)?.remove(0);
    let url = client.resolve(&format!("{}/issues/{number}/labels/{}", repo_path(repo, number)?, escaped(&label)));
    client.rest_write("DELETE", &url, None).map(|_| ())
}

pub fn request_reviewers(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/pulls/{number}/requested_reviewers", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"reviewers": names_of(logins, Named::Reviewer, true)?}))).map(|_| ())
}

pub fn remove_reviewers(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/pulls/{number}/requested_reviewers", repo_path(repo, number)?));
    client.rest_write("DELETE", &url, Some(&json!({"reviewers": names_of(logins, Named::Reviewer, true)?}))).map(|_| ())
}

pub fn submit_review(
    client: &Client,
    repo: &str,
    number: i64,
    event: ReviewEvent,
    text: &str,
) -> Result<(), GitHubError> {
    let mut body = json!({"event": event.rest()});
    if event.needs_text() || !text.trim().is_empty() {
        body["body"] = json!(text_of(text, Written::Review)?);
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
                return Err(GitHubError::Api(tlf!("The message is longer than {max} characters.", max = MAX_TEXT)));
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
        return Err(GitHubError::Api(
            answer["message"]
                .as_str()
                .map_or_else(|| tlf!("{service} did not merge the pull request", service = service()), str::to_string),
        ));
    }
    Ok(())
}

const READY: &str =
    "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { pullRequest { id } } }";
const DRAFT: &str =
    "mutation($id: ID!) { convertPullRequestToDraft(input: {pullRequestId: $id}) { pullRequest { id } } }";
const AUTO_ON: &str = "mutation($id: ID!, $method: PullRequestMergeMethod!, $title: String, $body: String) { enablePullRequestAutoMerge(input: {pullRequestId: $id, mergeMethod: $method, commitHeadline: $title, commitBody: $body}) { pullRequest { id } } }";
const AUTO_OFF: &str =
    "mutation($id: ID!) { disablePullRequestAutoMerge(input: {pullRequestId: $id}) { pullRequest { id } } }";
const RESOLVE: &str = "mutation($id: ID!) { resolveReviewThread(input: {threadId: $id}) { thread { id } } }";
const UNRESOLVE: &str = "mutation($id: ID!) { unresolveReviewThread(input: {threadId: $id}) { thread { id } } }";
const REPLY: &str = "mutation($id: ID!, $body: String!) { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: $id, body: $body}) { comment { id } } }";

/// Runs one mutation and requires its payload: GraphQL answers 200 with `errors` when it refuses.
pub(crate) fn mutate(client: &Client, document: &str, name: &str, variables: Value) -> Result<(), GitHubError> {
    let response = client.graphql_write(document, variables)?;
    if response.data[name].is_object() {
        return Ok(());
    }
    Err(GitHubError::Api(
        response.warnings.first().cloned().unwrap_or_else(|| tlf!("{service} did not do it", service = service())),
    ))
}

pub fn set_draft(client: &Client, node_id: &str, draft: bool) -> Result<(), GitHubError> {
    let (document, name) =
        if draft { (DRAFT, "convertPullRequestToDraft") } else { (READY, "markPullRequestReadyForReview") };
    mutate(client, document, name, json!({"id": node_ok(node_id)?}))
}

/// `Some` turns auto-merge on with that method and message; `None` turns it off.
pub fn set_auto_merge(
    client: &Client,
    node_id: &str,
    on: Option<(MergeMethod, Option<String>, Option<String>)>,
) -> Result<(), GitHubError> {
    let id = node_ok(node_id)?;
    match on {
        None => mutate(client, AUTO_OFF, "disablePullRequestAutoMerge", json!({"id": id})),
        Some((method, title, body)) => {
            let (title, body) = if method.has_message() {
                (title.map(|text| title_of(&text)).transpose()?, body)
            } else {
                (None, None)
            };
            mutate(
                client,
                AUTO_ON,
                "enablePullRequestAutoMerge",
                json!({"id": id, "method": method.graphql(), "title": title, "body": body}),
            )
        }
    }
}

pub fn resolve_thread(client: &Client, thread_id: &str, resolve: bool) -> Result<(), GitHubError> {
    let (document, name) =
        if resolve { (RESOLVE, "resolveReviewThread") } else { (UNRESOLVE, "unresolveReviewThread") };
    mutate(client, document, name, json!({"id": node_ok(thread_id)?}))
}

pub fn reply_in_thread(client: &Client, thread_id: &str, text: &str) -> Result<(), GitHubError> {
    mutate(
        client,
        REPLY,
        "addPullRequestReviewThreadReply",
        json!({"id": node_ok(thread_id)?, "body": text_of(text, Written::Reply)?}),
    )
}

/// The reactions GitHub offers, in the order its own picker shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactionKind {
    ThumbsUp,
    ThumbsDown,
    Laugh,
    Hooray,
    Confused,
    Heart,
    Rocket,
    Eyes,
}

impl ReactionKind {
    pub const ALL: [ReactionKind; 8] = [
        ReactionKind::ThumbsUp,
        ReactionKind::ThumbsDown,
        ReactionKind::Laugh,
        ReactionKind::Hooray,
        ReactionKind::Confused,
        ReactionKind::Heart,
        ReactionKind::Rocket,
        ReactionKind::Eyes,
    ];

    pub fn graphql(self) -> &'static str {
        match self {
            Self::ThumbsUp => "THUMBS_UP",
            Self::ThumbsDown => "THUMBS_DOWN",
            Self::Laugh => "LAUGH",
            Self::Hooray => "HOORAY",
            Self::Confused => "CONFUSED",
            Self::Heart => "HEART",
            Self::Rocket => "ROCKET",
            Self::Eyes => "EYES",
        }
    }

    pub fn from_graphql(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.graphql() == text)
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Self::ThumbsUp => "\u{1F44D}",
            Self::ThumbsDown => "\u{1F44E}",
            Self::Laugh => "\u{1F604}",
            Self::Hooray => "\u{1F389}",
            Self::Confused => "\u{1F615}",
            Self::Heart => "\u{2764}\u{FE0F}",
            Self::Rocket => "\u{1F680}",
            Self::Eyes => "\u{1F440}",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ThumbsUp => n_("Thumbs up"),
            Self::ThumbsDown => n_("Thumbs down"),
            Self::Laugh => n_("Laugh"),
            Self::Hooray => n_("Hooray"),
            Self::Confused => n_("Confused"),
            Self::Heart => n_("Heart"),
            Self::Rocket => n_("Rocket"),
            Self::Eyes => n_("Eyes"),
        }
    }
}

/// A comment of the page: one on the pull request itself, or one in a review thread. They are edited and deleted by different calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    Issue,
    Review,
}

const EDIT_ISSUE: &str =
    "mutation($id: ID!, $body: String!) { updateIssueComment(input: {id: $id, body: $body}) { issueComment { id } } }";
const EDIT_REVIEW: &str = "mutation($id: ID!, $body: String!) { updatePullRequestReviewComment(input: {pullRequestReviewCommentId: $id, body: $body}) { pullRequestReviewComment { id } } }";
const DELETE_ISSUE: &str = "mutation($id: ID!) { deleteIssueComment(input: {id: $id}) { clientMutationId } }";
const DELETE_REVIEW: &str =
    "mutation($id: ID!) { deletePullRequestReviewComment(input: {id: $id}) { clientMutationId } }";
const REACT: &str = "mutation($id: ID!, $content: ReactionContent!) { addReaction(input: {subjectId: $id, content: $content}) { reaction { content } } }";
const UNREACT: &str = "mutation($id: ID!, $content: ReactionContent!) { removeReaction(input: {subjectId: $id, content: $content}) { reaction { content } } }";

pub fn edit_comment(client: &Client, id: &str, kind: CommentKind, text: &str) -> Result<(), GitHubError> {
    let (document, name) = match kind {
        CommentKind::Issue => (EDIT_ISSUE, "updateIssueComment"),
        CommentKind::Review => (EDIT_REVIEW, "updatePullRequestReviewComment"),
    };
    mutate(client, document, name, json!({"id": node_ok(id)?, "body": text_of(text, Written::Comment)?}))
}

pub fn delete_comment(client: &Client, id: &str, kind: CommentKind) -> Result<(), GitHubError> {
    let (document, name) = match kind {
        CommentKind::Issue => (DELETE_ISSUE, "deleteIssueComment"),
        CommentKind::Review => (DELETE_REVIEW, "deletePullRequestReviewComment"),
    };
    mutate(client, document, name, json!({"id": node_ok(id)?}))
}

/// Puts a reaction on a comment, a review or the pull request itself (`subject_id` is its node id), or takes the person's own back.
pub fn set_reaction(client: &Client, subject_id: &str, kind: ReactionKind, on: bool) -> Result<(), GitHubError> {
    let (document, name) = if on { (REACT, "addReaction") } else { (UNREACT, "removeReaction") };
    mutate(client, document, name, json!({"id": node_ok(subject_id)?, "content": kind.graphql()}))
}

pub fn add_assignees(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/assignees", repo_path(repo, number)?));
    client.rest_write("POST", &url, Some(&json!({"assignees": names_of(logins, Named::Assignee, true)?}))).map(|_| ())
}

pub fn remove_assignees(client: &Client, repo: &str, number: i64, logins: &[String]) -> Result<(), GitHubError> {
    let url = client.resolve(&format!("{}/issues/{number}/assignees", repo_path(repo, number)?));
    client.rest_write("DELETE", &url, Some(&json!({"assignees": names_of(logins, Named::Assignee, true)?}))).map(|_| ())
}

/// `None` takes the milestone off.
pub fn set_milestone(client: &Client, repo: &str, number: i64, milestone: Option<i64>) -> Result<(), GitHubError> {
    if milestone.is_some_and(|milestone| milestone <= 0) {
        return Err(refused(&tl("That is not a milestone.")));
    }
    let url = client.resolve(&format!("{}/issues/{number}", repo_path(repo, number)?));
    client.rest_write("PATCH", &url, Some(&json!({"milestone": milestone}))).map(|_| ())
}

/// What a new pull request is made of. The head is a branch of the same repository; a fork is not offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPull {
    pub title: String,
    pub body: String,
    pub head: String,
    pub base: String,
    pub draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedPull {
    pub number: i64,
    pub url: String,
    pub node_id: String,
}

/// A branch name that Git accepts and that cannot be taken for an option or an address.
pub fn ref_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with(['-', '/'])
        && !name.ends_with(['/', '.'])
        && !name.ends_with(".lock")
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("@{")
        && name != "@"
        && name.chars().all(|character| !character.is_control() && !" ~^:?*[\\".contains(character))
}

/// Opens a pull request. The branch has to be on the remote already; GitHub's own sentence says so when it is not.
pub fn create_pull(client: &Client, repo: &str, new: &NewPull) -> Result<CreatedPull, GitHubError> {
    if !ref_ok(&new.head) || !ref_ok(&new.base) {
        return Err(refused(&tl("A branch name is not one Git accepts.")));
    }
    if new.head == new.base {
        return Err(refused(&tl("The branch and the one it goes into are the same.")));
    }
    if new.body.chars().count() > MAX_TEXT {
        return Err(GitHubError::Api(tlf!("The description is longer than {max} characters.", max = MAX_TEXT)));
    }
    let root = repo_root(repo).ok_or_else(|| refused(&tl("That is not a repository.")))?;
    let url = client.resolve(&format!("{root}/pulls"));
    let body = json!({"title": title_of(&new.title)?, "body": new.body, "head": new.head, "base": new.base, "draft": new.draft});
    let answer = client.rest_write("POST", &url, Some(&body))?;
    let number = answer["number"].as_i64().filter(|number| *number > 0);
    let url = answer["html_url"].as_str().filter(|url| !url.is_empty());
    match (number, url) {
        (Some(number), Some(url)) => Ok(CreatedPull {
            number,
            url: url.to_string(),
            node_id: answer["node_id"].as_str().unwrap_or_default().to_string(),
        }),
        _ => Err(GitHubError::Api(tlf!("{service} did not say which pull request it made.", service = service()))),
    }
}

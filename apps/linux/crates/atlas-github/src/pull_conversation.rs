//! What the conversation panel shows for one pull request: the description, the comments, the reviews and their threads.
//! Port of pull-conversation.swift. The `html` fields are GitHub's own `bodyHTML`, already cleaned by GitHub.

use atlas_core::text::n_;
use serde_json::Value;

use crate::json::Lenient;
use crate::pull_detail::Lifecycle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullLabel {
    pub name: String,
    /// Six hex digits as GitHub sends them, or empty.
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationComment {
    pub id: String,
    pub author: String,
    pub avatar_url: String,
    /// Owner, Member, Collaborator or Contributor; empty when GitHub says nothing useful.
    pub association: String,
    pub created_at: String,
    pub html: String,
    pub url: String,
    /// Only on a comment in a review thread: the lines of the diff it is about.
    pub diff_hunk: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewVerdict {
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullReview {
    pub id: String,
    pub author: String,
    pub avatar_url: String,
    pub verdict: ReviewVerdict,
    pub submitted_at: String,
    pub html: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewThread {
    pub id: String,
    pub path: String,
    pub line: Option<i64>,
    pub is_resolved: bool,
    pub is_outdated: bool,
    pub comments: Vec<ConversationComment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullConversation {
    pub number: i64,
    pub repo: String,
    pub title: String,
    pub url: String,
    pub lifecycle: Lifecycle,
    pub is_draft: bool,
    pub author: String,
    pub avatar_url: String,
    pub created_at: String,
    pub merged_at: Option<String>,
    pub closed_at: Option<String>,
    pub merged_by: Option<String>,
    pub branch: String,
    pub base: String,
    pub commit_count: i64,
    pub description_html: String,
    pub labels: Vec<PullLabel>,
    pub assignees: Vec<String>,
    pub milestone: Option<String>,
    /// GitHub's mergeStateStatus: CLEAN, BEHIND, BLOCKED, DIRTY, DRAFT, HAS_HOOKS, UNSTABLE or UNKNOWN.
    pub merge_status: String,
    pub comments: Vec<ConversationComment>,
    pub comment_count: i64,
    pub reviews: Vec<PullReview>,
    pub review_count: i64,
    pub threads: Vec<ReviewThread>,
    pub thread_count: i64,
}

/// Read apart from the inspector's query, so a field a server does not know fails this panel and not the inspector.
pub const CONVERSATION_DOCUMENT: &str = r#"
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt mergedAt closedAt headRefName baseRefName mergeStateStatus bodyHTML
      author { login avatarUrl }
      mergedBy { login }
      commits { totalCount }
      labels(first: 20) { nodes { name color } }
      assignees(first: 10) { nodes { login } }
      milestone { title }
      comments(first: 50) { totalCount nodes { id bodyHTML createdAt url authorAssociation author { login avatarUrl } } }
      reviews(first: 50) { totalCount nodes { id state bodyHTML submittedAt url author { login avatarUrl } } }
      reviewThreads(first: 30) { totalCount nodes { id isResolved isOutdated path line
        comments(first: 20) { nodes { id bodyHTML createdAt url diffHunk authorAssociation author { login avatarUrl } } } } }
    }
  }
}
"#;

fn text(node: &Value, key: &str) -> String {
    node[key].text().unwrap_or_default().to_string()
}

fn person(node: &Value) -> String {
    node["author"]["login"].text().unwrap_or("ghost").to_string()
}

fn comment(node: &Value) -> Option<ConversationComment> {
    let id = node["id"].text()?;
    let association = match node["authorAssociation"].text() {
        Some("OWNER") => n_("Owner"),
        Some("MEMBER") => n_("Member"),
        Some("COLLABORATOR") => n_("Collaborator"),
        Some("CONTRIBUTOR") => n_("Contributor"),
        _ => "",
    };
    Some(ConversationComment {
        id: id.to_string(),
        author: person(node),
        avatar_url: text(&node["author"], "avatarUrl"),
        association: association.to_string(),
        created_at: text(node, "createdAt"),
        html: text(node, "bodyHTML"),
        url: text(node, "url"),
        diff_hunk: text(node, "diffHunk"),
    })
}

fn review(node: &Value) -> Option<PullReview> {
    let id = node["id"].text()?;
    let verdict = match node["state"].text() {
        Some("APPROVED") => ReviewVerdict::Approved,
        Some("CHANGES_REQUESTED") => ReviewVerdict::ChangesRequested,
        Some("DISMISSED") => ReviewVerdict::Dismissed,
        Some("PENDING") => ReviewVerdict::Pending,
        _ => ReviewVerdict::Commented,
    };
    Some(PullReview {
        id: id.to_string(),
        author: person(node),
        avatar_url: text(&node["author"], "avatarUrl"),
        verdict,
        submitted_at: text(node, "submittedAt"),
        html: text(node, "bodyHTML"),
        url: text(node, "url"),
    })
}

fn thread(node: &Value) -> Option<ReviewThread> {
    Some(ReviewThread {
        id: node["id"].text()?.to_string(),
        path: text(node, "path"),
        line: node["line"].int(),
        is_resolved: node["isResolved"].flag() == Some(true),
        is_outdated: node["isOutdated"].flag() == Some(true),
        comments: node["comments"]["nodes"].items().iter().filter_map(comment).collect(),
    })
}

/// GitHub only lets a colour through that is six hex digits, so a label can use it as a background.
fn label(node: &Value) -> Option<PullLabel> {
    let name = node["name"].text()?;
    let color = node["color"].text().unwrap_or_default();
    let valid = color.len() == 6 && color.bytes().all(|byte| byte.is_ascii_hexdigit());
    Some(PullLabel { name: name.to_string(), color: if valid { color.to_string() } else { String::new() } })
}

fn total(node: &Value) -> i64 {
    node["totalCount"].int().unwrap_or(0)
}

pub fn map_pull_conversation(node: &Value, repo: &str) -> Option<PullConversation> {
    let number = node["number"].int()?;
    let lifecycle = match node["state"].text() {
        Some("MERGED") => Lifecycle::Merged,
        Some("CLOSED") => Lifecycle::Closed,
        _ => Lifecycle::Open,
    };
    Some(PullConversation {
        number,
        repo: repo.to_string(),
        title: text(node, "title"),
        url: text(node, "url"),
        lifecycle,
        is_draft: node["isDraft"].flag() == Some(true),
        author: person(node),
        avatar_url: text(&node["author"], "avatarUrl"),
        created_at: text(node, "createdAt"),
        merged_at: node["mergedAt"].text().map(str::to_string),
        closed_at: node["closedAt"].text().map(str::to_string),
        merged_by: node["mergedBy"]["login"].text().map(str::to_string),
        branch: text(node, "headRefName"),
        base: text(node, "baseRefName"),
        commit_count: total(&node["commits"]),
        description_html: text(node, "bodyHTML"),
        labels: node["labels"]["nodes"].items().iter().filter_map(label).collect(),
        assignees: node["assignees"]["nodes"]
            .items()
            .iter()
            .filter_map(|who| who["login"].text().map(str::to_string))
            .collect(),
        milestone: node["milestone"]["title"].text().filter(|title| !title.is_empty()).map(str::to_string),
        merge_status: node["mergeStateStatus"].text().unwrap_or("UNKNOWN").to_string(),
        comments: node["comments"]["nodes"].items().iter().filter_map(comment).collect(),
        comment_count: total(&node["comments"]),
        reviews: node["reviews"]["nodes"].items().iter().filter_map(review).collect(),
        review_count: total(&node["reviews"]),
        threads: node["reviewThreads"]["nodes"].items().iter().filter_map(thread).collect(),
        thread_count: total(&node["reviewThreads"]),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_comment_needs_an_id_and_keeps_only_the_useful_associations() {
        assert_eq!(comment(&json!({"bodyHTML": "<p>x</p>"})), None);
        let node = |association: &str| json!({"id": "IC_1", "authorAssociation": association, "author": {"login": "mira", "avatarUrl": "https://a/b"}});
        assert_eq!(comment(&node("OWNER")).unwrap().association, "Owner");
        assert_eq!(comment(&node("MEMBER")).unwrap().association, "Member");
        assert_eq!(comment(&node("COLLABORATOR")).unwrap().association, "Collaborator");
        assert_eq!(comment(&node("CONTRIBUTOR")).unwrap().association, "Contributor");
        for quiet in ["NONE", "FIRST_TIMER", "FIRST_TIME_CONTRIBUTOR", "MANNEQUIN", "SOMETHING_NEW"] {
            assert_eq!(comment(&node(quiet)).unwrap().association, "", "{quiet}");
        }
        let found = comment(&node("NONE")).unwrap();
        assert_eq!((found.author.as_str(), found.avatar_url.as_str()), ("mira", "https://a/b"));
    }

    #[test]
    fn a_comment_from_a_deleted_account_is_by_ghost() {
        assert_eq!(comment(&json!({"id": "IC_2", "author": null})).unwrap().author, "ghost");
    }

    #[test]
    fn a_review_state_becomes_a_verdict() {
        let verdict = |state: &str| review(&json!({"id": "R", "state": state})).unwrap().verdict;
        assert_eq!(verdict("APPROVED"), ReviewVerdict::Approved);
        assert_eq!(verdict("CHANGES_REQUESTED"), ReviewVerdict::ChangesRequested);
        assert_eq!(verdict("DISMISSED"), ReviewVerdict::Dismissed);
        assert_eq!(verdict("PENDING"), ReviewVerdict::Pending);
        assert_eq!(verdict("COMMENTED"), ReviewVerdict::Commented);
        assert_eq!(verdict("SOMETHING_NEW"), ReviewVerdict::Commented);
    }

    #[test]
    fn a_label_colour_is_kept_only_when_it_is_six_hex_digits() {
        let color = |value: &str| label(&json!({"name": "bug", "color": value})).unwrap().color;
        assert_eq!(color("1d76db"), "1d76db");
        assert_eq!(color("D93F0B"), "D93F0B");
        assert_eq!(color("fff"), "");
        assert_eq!(color("12345g"), "");
        assert_eq!(color("red; background: url(x)"), "");
        assert_eq!(label(&json!({"color": "1d76db"})), None);
    }

    #[test]
    fn a_thread_without_a_line_keeps_the_path_and_its_flags() {
        let found = thread(&json!({"id": "T", "path": "src/a.rs", "line": null, "isResolved": true, "isOutdated": true, "comments": {"nodes": [{"id": "C"}, {"body": "no id"}]}})).unwrap();
        assert_eq!(
            (found.path.as_str(), found.line, found.is_resolved, found.is_outdated, found.comments.len()),
            ("src/a.rs", None, true, true, 1)
        );
        assert_eq!(thread(&json!({"path": "x"})), None);
    }

    #[test]
    fn a_pull_request_maps_with_its_totals_and_defaults() {
        let node = json!({
            "number": 7, "title": "T", "url": "https://github.com/a/b/pull/7", "state": "MERGED", "mergedBy": {"login": "priya"}, "mergedAt": "2026-12-16T09:00:00Z",
            "commits": {"totalCount": 3}, "comments": {"totalCount": 60, "nodes": [{"id": "C"}]}, "reviews": {"totalCount": 1, "nodes": []},
            "reviewThreads": {"totalCount": 2, "nodes": [{"id": "T"}]}, "labels": {"nodes": [{"name": "x", "color": "00ff00"}]}, "assignees": {"nodes": [{"login": "mira"}]},
        });
        let found = map_pull_conversation(&node, "a/b").unwrap();
        assert_eq!(
            (found.number, found.lifecycle, found.merged_by.as_deref(), found.commit_count),
            (7, Lifecycle::Merged, Some("priya"), 3)
        );
        assert_eq!((found.comments.len(), found.comment_count, found.review_count, found.thread_count), (1, 60, 1, 2));
        assert_eq!(
            (found.merge_status.as_str(), found.author.as_str(), found.labels.len(), found.assignees.len()),
            ("UNKNOWN", "ghost", 1, 1)
        );
        assert_eq!(map_pull_conversation(&json!({"title": "no number"}), "a/b"), None);
    }
}

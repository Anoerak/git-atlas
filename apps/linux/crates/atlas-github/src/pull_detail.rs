//! What the inspector shows for one pull request: more than the search result carries, read when the pull request is selected.
//! Port of pull-request-detail.swift.

use atlas_core::status::{ChangeStatus, FileChange};
use serde_json::Value;

use crate::json::Lenient;
use crate::pull_request::{MergeableState, ReviewState};
use crate::time::parse_timestamp_ms;

/// A hundred files a page; a pull request with more is read page by page up to this many pages.
pub const MAX_FILE_PAGES: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Passed,
    Failed,
    Running,
    Queued,
}

impl CheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Running => "running",
            Self::Queued => "queued",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub name: String,
    pub status: CheckStatus,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

impl CheckItem {
    /// "1m 12s" for a finished check, the time so far for a running one, nothing for one that has not started.
    pub fn duration(&self, now_ms: i64) -> Option<String> {
        let start = self.started_at.as_deref().and_then(parse_timestamp_ms)?;
        let end = match self.completed_at.as_deref().and_then(parse_timestamp_ms) {
            Some(end) => end,
            None if self.status == CheckStatus::Running => now_ms,
            None => return None,
        };
        let seconds = (((end - start) as f64) / 1000.0).round().max(0.0) as i64;
        Some(if seconds >= 60 { format!("{}m {}s", seconds / 60, seconds % 60) } else { format!("{seconds}s") })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    Open,
    Merged,
    Closed,
}

impl Lifecycle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Merged => "merged",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestDetail {
    pub number: i64,
    pub repo: String,
    pub title: String,
    pub url: String,
    pub lifecycle: Lifecycle,
    pub is_draft: bool,
    pub author: String,
    pub created_at: String,
    pub branch: String,
    pub base: String,
    pub additions: i64,
    pub deletions: i64,
    pub changed_files: i64,
    pub review: ReviewState,
    pub mergeable: MergeableState,
    pub requested_reviewers: Vec<String>,
    pub checks: Vec<CheckItem>,
    /// As many files as were read (see `MAX_FILE_PAGES`). A renamed file carries its new path only.
    pub files: Vec<FileChange>,
}

pub const DETAIL_DOCUMENT: &str = r#"
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt headRefName baseRefName additions deletions changedFiles reviewDecision mergeable
      author { login }
      files(first: 100) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
      reviewRequests(first: 10) { nodes { requestedReviewer { __typename ... on User { login name } ... on Team { name } } } }
      commits(last: 1) { nodes { commit { statusCheckRollup { contexts(first: 100) { nodes {
        __typename
        ... on CheckRun { name status conclusion startedAt completedAt }
        ... on StatusContext { context state createdAt }
      } } } } } }
    }
  }
}
"#;

/// The pages after the first, which carry nothing but files.
pub const MORE_FILES_DOCUMENT: &str = r#"
query ($owner: String!, $name: String!, $number: Int!, $after: String!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      files(first: 100, after: $after) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
    }
  }
}
"#;

pub fn changed_file(node: &Value) -> Option<FileChange> {
    let path = node["path"].text()?;
    let status = match node["changeType"].text() {
        Some("ADDED") => ChangeStatus::A,
        Some("DELETED") => ChangeStatus::D,
        Some("RENAMED") => ChangeStatus::R,
        Some("COPIED") => ChangeStatus::C,
        Some("CHANGED") => ChangeStatus::T,
        _ => ChangeStatus::M,
    };
    Some(FileChange {
        path: path.to_string(),
        old_path: None,
        status,
        additions: node["additions"].int().map(|n| n.max(0) as u32),
        deletions: node["deletions"].int().map(|n| n.max(0) as u32),
    })
}

fn check_item(node: &Value) -> Option<CheckItem> {
    match node["__typename"].text() {
        Some("CheckRun") => {
            let status = match node["status"].text() {
                Some("COMPLETED") => match node["conclusion"].text() {
                    Some("SUCCESS" | "NEUTRAL" | "SKIPPED") => CheckStatus::Passed,
                    _ => CheckStatus::Failed,
                },
                Some("IN_PROGRESS") => CheckStatus::Running,
                _ => CheckStatus::Queued,
            };
            Some(CheckItem {
                name: node["name"].text()?.to_string(),
                status,
                started_at: node["startedAt"].text().map(str::to_string),
                completed_at: node["completedAt"].text().map(str::to_string),
            })
        }
        Some("StatusContext") => {
            let status = match node["state"].text() {
                Some("SUCCESS") => CheckStatus::Passed,
                Some("FAILURE" | "ERROR") => CheckStatus::Failed,
                _ => CheckStatus::Running,
            };
            Some(CheckItem {
                name: node["context"].text()?.to_string(),
                status,
                started_at: node["createdAt"].text().map(str::to_string),
                completed_at: None,
            })
        }
        _ => None,
    }
}

pub fn map_pull_request_detail(node: &Value, repo: &str) -> Option<PullRequestDetail> {
    let number = node["number"].int()?;
    let url = node["url"].text()?;
    let reviewers = node["reviewRequests"]["nodes"]
        .items()
        .iter()
        .filter_map(|request| {
            let who = &request["requestedReviewer"];
            who["name"].text().filter(|name| !name.is_empty()).or_else(|| who["login"].text()).map(str::to_string)
        })
        .collect();
    let lifecycle = match node["state"].text() {
        Some("MERGED") => Lifecycle::Merged,
        Some("CLOSED") => Lifecycle::Closed,
        _ => Lifecycle::Open,
    };
    let contexts = node["commits"]["nodes"]
        .items()
        .first()
        .map_or(&[][..], |commit| commit["commit"]["statusCheckRollup"]["contexts"]["nodes"].items());
    Some(PullRequestDetail {
        number,
        repo: repo.to_string(),
        title: node["title"].text().unwrap_or_default().to_string(),
        url: url.to_string(),
        lifecycle,
        is_draft: node["isDraft"].flag() == Some(true),
        author: node["author"]["login"].text().unwrap_or("ghost").to_string(),
        created_at: node["createdAt"].text().unwrap_or_default().to_string(),
        branch: node["headRefName"].text().unwrap_or_default().to_string(),
        base: node["baseRefName"].text().unwrap_or_default().to_string(),
        additions: node["additions"].int().unwrap_or(0),
        deletions: node["deletions"].int().unwrap_or(0),
        changed_files: node["changedFiles"].int().unwrap_or(0),
        review: match node["reviewDecision"].text() {
            Some("APPROVED") => ReviewState::Approved,
            Some("CHANGES_REQUESTED") => ReviewState::ChangesRequested,
            Some("REVIEW_REQUIRED") => ReviewState::Required,
            _ => ReviewState::None,
        },
        mergeable: match node["mergeable"].text() {
            Some("CONFLICTING") => MergeableState::Conflicting,
            Some("MERGEABLE") => MergeableState::Mergeable,
            _ => MergeableState::Unknown,
        },
        requested_reviewers: reviewers,
        checks: contexts.iter().filter_map(check_item).collect(),
        files: node["files"]["nodes"].items().iter().filter_map(changed_file).collect(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn run(status: CheckStatus, started: Option<&str>, completed: Option<&str>) -> CheckItem {
        CheckItem {
            name: "build".into(),
            status,
            started_at: started.map(str::to_string),
            completed_at: completed.map(str::to_string),
        }
    }

    #[test]
    fn a_check_says_how_long_it_took_or_has_taken() {
        let now = parse_timestamp_ms("2026-12-16T09:05:00Z").unwrap();
        assert_eq!(
            run(CheckStatus::Passed, Some("2026-12-16T09:00:00Z"), Some("2026-12-16T09:01:12Z"))
                .duration(now)
                .as_deref(),
            Some("1m 12s")
        );
        assert_eq!(
            run(CheckStatus::Passed, Some("2026-12-16T09:00:00Z"), Some("2026-12-16T09:00:41Z"))
                .duration(now)
                .as_deref(),
            Some("41s")
        );
        assert_eq!(
            run(CheckStatus::Running, Some("2026-12-16T09:00:00Z"), None).duration(now).as_deref(),
            Some("5m 0s"),
            "a running check counts up to now"
        );
        assert_eq!(run(CheckStatus::Queued, None, None).duration(now), None);
        assert_eq!(
            run(CheckStatus::Failed, Some("2026-12-16T09:00:00Z"), None).duration(now),
            None,
            "a finished check with no end has no time"
        );
        assert_eq!(
            run(CheckStatus::Passed, Some("2026-12-16T09:02:00Z"), Some("2026-12-16T09:00:00Z"))
                .duration(now)
                .as_deref(),
            Some("0s"),
            "never negative"
        );
    }

    #[test]
    fn a_check_run_and_a_status_context_become_a_status_each() {
        let node = |kind: &str, fields: Value| {
            let mut value = fields;
            value["__typename"] = json!(kind);
            value
        };
        let status = |value: Value| check_item(&value).map(|check| check.status);
        let completed =
            |conclusion: &str| node("CheckRun", json!({"name": "a", "status": "COMPLETED", "conclusion": conclusion}));
        assert_eq!(status(completed("SUCCESS")), Some(CheckStatus::Passed));
        assert_eq!(status(completed("NEUTRAL")), Some(CheckStatus::Passed));
        assert_eq!(status(completed("SKIPPED")), Some(CheckStatus::Passed));
        assert_eq!(status(completed("FAILURE")), Some(CheckStatus::Failed));
        assert_eq!(status(completed("CANCELLED")), Some(CheckStatus::Failed));
        assert_eq!(status(node("CheckRun", json!({"name": "a", "status": "IN_PROGRESS"}))), Some(CheckStatus::Running));
        assert_eq!(status(node("CheckRun", json!({"name": "a", "status": "QUEUED"}))), Some(CheckStatus::Queued));
        assert_eq!(
            status(node("StatusContext", json!({"context": "ci", "state": "SUCCESS"}))),
            Some(CheckStatus::Passed)
        );
        assert_eq!(
            status(node("StatusContext", json!({"context": "ci", "state": "ERROR"}))),
            Some(CheckStatus::Failed)
        );
        assert_eq!(
            status(node("StatusContext", json!({"context": "ci", "state": "PENDING"}))),
            Some(CheckStatus::Running)
        );
        assert_eq!(status(node("CheckRun", json!({"status": "COMPLETED"}))), None, "a check with no name is dropped");
        assert_eq!(status(node("Other", json!({"name": "a"}))), None);
    }

    #[test]
    fn a_pull_request_node_maps_with_its_defaults() {
        let node = json!({"number": 7, "url": "https://github.com/a/b/pull/7", "state": "MERGED", "reviewDecision": "APPROVED", "mergeable": "CONFLICTING"});
        let detail = map_pull_request_detail(&node, "a/b").unwrap();
        assert_eq!(
            (detail.lifecycle, detail.review, detail.mergeable, detail.author.as_str()),
            (Lifecycle::Merged, ReviewState::Approved, MergeableState::Conflicting, "ghost")
        );
        assert!(detail.checks.is_empty() && detail.files.is_empty() && detail.requested_reviewers.is_empty());
        assert!(map_pull_request_detail(&json!({"number": 7}), "a/b").is_none(), "no address, no detail");
        assert!(map_pull_request_detail(&json!({"url": "x"}), "a/b").is_none(), "no number, no detail");
    }

    #[test]
    fn a_reviewer_is_named_by_name_then_login_and_a_hidden_one_is_skipped() {
        let node = json!({"number": 1, "url": "u", "reviewRequests": {"nodes": [
            {"requestedReviewer": {"__typename": "User", "login": "priya-n", "name": "Priya N."}},
            {"requestedReviewer": {"__typename": "User", "login": "devon-t", "name": ""}},
            {"requestedReviewer": {"__typename": "Team", "name": "core"}},
            {"requestedReviewer": null},
        ]}});
        assert_eq!(map_pull_request_detail(&node, "a/b").unwrap().requested_reviewers, ["Priya N.", "devon-t", "core"]);
    }

    #[test]
    fn a_file_change_type_maps_to_a_status_and_a_file_without_a_path_is_dropped() {
        let status = |kind: &str| changed_file(&json!({"path": "p", "changeType": kind})).unwrap().status;
        assert_eq!(
            (
                status("ADDED"),
                status("DELETED"),
                status("RENAMED"),
                status("COPIED"),
                status("CHANGED"),
                status("MODIFIED")
            ),
            (ChangeStatus::A, ChangeStatus::D, ChangeStatus::R, ChangeStatus::C, ChangeStatus::T, ChangeStatus::M)
        );
        assert!(changed_file(&json!({"changeType": "ADDED"})).is_none());
        let file = changed_file(&json!({"path": "p", "additions": 3, "deletions": 1})).unwrap();
        assert_eq!((file.additions, file.deletions, file.old_path), (Some(3), Some(1), None));
    }
}

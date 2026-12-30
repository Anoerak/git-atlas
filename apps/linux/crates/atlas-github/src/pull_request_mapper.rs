use serde_json::Value;

use crate::json::{Lenient, null};
use crate::pull_request::{CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState};

const PASSED: [&str; 3] = ["SUCCESS", "NEUTRAL", "SKIPPED"];
const PENDING: [&str; 6] = ["PENDING", "QUEUED", "IN_PROGRESS", "WAITING", "EXPECTED", "STALE"];
const FAILED: [&str; 6] = ["FAILURE", "ERROR", "TIMED_OUT", "CANCELLED", "ACTION_REQUIRED", "STARTUP_FAILURE"];

fn checks_state(rollup: &str) -> ChecksState {
    match rollup {
        "SUCCESS" => ChecksState::Success,
        "FAILURE" | "ERROR" => ChecksState::Failure,
        "PENDING" | "EXPECTED" => ChecksState::Pending,
        _ => ChecksState::None,
    }
}

fn review_state(decision: &str) -> ReviewState {
    match decision {
        "APPROVED" => ReviewState::Approved,
        "CHANGES_REQUESTED" => ReviewState::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewState::Required,
        _ => ReviewState::None,
    }
}

fn mergeable_state(text: &str) -> MergeableState {
    match text.to_lowercase().as_str() {
        "mergeable" => MergeableState::Mergeable,
        "conflicting" => MergeableState::Conflicting,
        _ => MergeableState::Unknown,
    }
}

fn count_checks(contexts: &Value) -> Option<CheckCounts> {
    if !contexts.is_object() {
        return None;
    }
    let mut counts = CheckCounts::default();
    for entry in contexts["checkRunCountsByState"].items().iter().chain(contexts["statusContextCountsByState"].items())
    {
        let state = entry["state"].text().unwrap_or("");
        let count = entry["count"].int().unwrap_or(0);
        if PASSED.contains(&state) {
            counts.passed += count;
        } else if FAILED.contains(&state) {
            counts.failed += count;
        } else if PENDING.contains(&state) {
            counts.pending += count;
        }
    }
    Some(counts)
}

/// One search result node of the pull request search, or `None` when it is not a usable pull request.
pub fn map_search_node(node: &Value) -> Option<PullRequest> {
    if node["__typename"].text() != Some("PullRequest") {
        return None;
    }
    let number = node["number"].int()?;
    let url = node["url"].text()?;
    let updated_at = node["updatedAt"].text()?;
    let repo = node["repository"]["nameWithOwner"].text()?;
    let rollup = node["commits"]["nodes"].items().first().map_or(null(), |first| &first["commit"]["statusCheckRollup"]);
    let author = &node["author"];
    Some(PullRequest {
        number,
        title: node["title"].text().unwrap_or("").to_string(),
        url: url.to_string(),
        repo: repo.to_string(),
        is_draft: node["isDraft"].flag() == Some(true),
        created_at: node["createdAt"].text().unwrap_or(updated_at).to_string(),
        updated_at: updated_at.to_string(),
        author: author["login"].text().unwrap_or("ghost").to_string(),
        author_is_bot: author["__typename"].text() == Some("Bot"),
        branch: node["headRefName"].text().unwrap_or("").to_string(),
        is_cross_repository: node["isCrossRepository"].flag() == Some(true),
        labels: node["labels"]["nodes"]
            .items()
            .iter()
            .filter_map(|label| label["name"].text().map(str::to_string))
            .collect(),
        mergeable: mergeable_state(node["mergeable"].text().unwrap_or("")),
        checks: checks_state(rollup["state"].text().unwrap_or("")),
        check_counts: count_checks(&rollup["contexts"]),
        review: review_state(node["reviewDecision"].text().unwrap_or("")),
        has_pending_review_requests: node["reviewRequests"]["totalCount"].int().unwrap_or(0) > 0,
        author_avatar: author["avatarUrl"].text().map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn node() -> Value {
        json!({
            "__typename": "PullRequest", "number": 5, "title": "T", "url": "https://github.com/a/b/pull/5", "updatedAt": "2026-12-15T10:00:00Z",
            "repository": {"nameWithOwner": "a/b"}
        })
    }

    #[test]
    fn a_bare_node_gets_the_defaults() {
        let pr = map_search_node(&node()).unwrap();
        assert_eq!(
            (pr.author.as_str(), pr.branch.as_str(), pr.created_at.as_str()),
            ("ghost", "", "2026-12-15T10:00:00Z")
        );
        assert_eq!(
            (pr.mergeable, pr.checks, pr.review),
            (MergeableState::Unknown, ChecksState::None, ReviewState::None)
        );
        assert!(
            pr.check_counts.is_none() && pr.author_avatar.is_none() && !pr.is_draft && !pr.has_pending_review_requests
        );
    }

    #[test]
    fn what_is_not_a_usable_pull_request_is_dropped() {
        assert!(map_search_node(&Value::Null).is_none());
        assert!(map_search_node(&json!({"__typename": "Issue", "number": 1})).is_none());
        for key in ["number", "url", "updatedAt"] {
            let mut broken = node();
            broken.as_object_mut().unwrap().remove(key);
            assert!(map_search_node(&broken).is_none(), "without {key}");
        }
        let mut no_repo = node();
        no_repo["repository"] = json!({});
        assert!(map_search_node(&no_repo).is_none());
    }

    #[test]
    fn checks_are_counted_from_both_kinds_of_context() {
        let mut full = node();
        full["commits"] = json!({"nodes": [{"commit": {"statusCheckRollup": {"state": "ERROR", "contexts": {
            "checkRunCountsByState": [{"state": "SUCCESS", "count": 2}, {"state": "SKIPPED", "count": 1}, {"state": "IN_PROGRESS", "count": 4}, {"state": "TIMED_OUT", "count": 1}],
            "statusContextCountsByState": [{"state": "FAILURE", "count": 3}, {"state": "UNKNOWN_STATE", "count": 9}, {"state": "PENDING"}]
        }}}}]});
        let pr = map_search_node(&full).unwrap();
        assert_eq!(pr.checks, ChecksState::Failure);
        assert_eq!(pr.check_counts, Some(CheckCounts { passed: 3, failed: 4, pending: 4 }));
    }

    #[test]
    fn the_decision_the_mergeable_flag_and_the_author_are_read() {
        let mut full = node();
        full["reviewDecision"] = json!("CHANGES_REQUESTED");
        full["mergeable"] = json!("CONFLICTING");
        full["isDraft"] = json!(true);
        full["author"] = json!({"__typename": "Bot", "login": "dependabot", "avatarUrl": "https://x/a.png"});
        full["labels"] = json!({"nodes": [{"name": "api"}, {"nope": 1}, {"name": "ci"}]});
        full["reviewRequests"] = json!({"totalCount": 2});
        let pr = map_search_node(&full).unwrap();
        assert_eq!(
            (pr.review, pr.mergeable, pr.is_draft, pr.author_is_bot),
            (ReviewState::ChangesRequested, MergeableState::Conflicting, true, true)
        );
        assert_eq!(
            (pr.author.as_str(), pr.author_avatar.as_deref(), pr.has_pending_review_requests),
            ("dependabot", Some("https://x/a.png"), true)
        );
        assert_eq!(pr.labels, ["api", "ci"]);
    }
}

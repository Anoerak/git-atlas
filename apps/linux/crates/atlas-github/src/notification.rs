//! A GitHub notification thread as the inbox shows it, how it is read from GitHub's answer, and the words and the order it is shown in.

use atlas_core::text::{n_, tl};
use std::cmp::Ordering;

use serde_json::{Map, Value, json};

use crate::json::Lenient;
use crate::time::parse_timestamp_ms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub id: String,
    pub unread: bool,
    /// GitHub's reason, such as review_requested, mention, assign or ci_activity.
    pub reason: String,
    pub updated_at: String,
    pub title: String,
    /// Issue, PullRequest, CheckSuite, Commit, Release, Discussion, ...
    pub subject_type: String,
    pub repo: String,
    /// The page in the browser for the thread.
    pub web_url: String,
    /// Pull request or issue number; other kinds of thread have none.
    pub number: Option<i64>,
}

impl Notification {
    /// The same names and shapes the extension's own notification has; a value that is absent has no key.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), json!(self.id));
        map.insert("unread".into(), json!(self.unread));
        map.insert("reason".into(), json!(self.reason));
        map.insert("updatedAt".into(), json!(self.updated_at));
        map.insert("title".into(), json!(self.title));
        map.insert("subjectType".into(), json!(self.subject_type));
        map.insert("repo".into(), json!(self.repo));
        map.insert("webUrl".into(), json!(self.web_url));
        if let Some(number) = self.number {
            map.insert("number".into(), json!(number));
        }
        Value::Object(map)
    }
}

fn last_segment(url: Option<&str>) -> Option<&str> {
    url?.split('/').rfind(|part| !part.is_empty())
}

// The subject only carries API URLs, so the page in the browser is rebuilt from the repository's own page.
fn web_url(repo_page: &str, kind: &str, reason: &str, subject_url: Option<&str>) -> String {
    let last = last_segment(subject_url);
    let with = |folder: &str| last.map_or_else(|| repo_page.to_string(), |last| format!("{repo_page}/{folder}/{last}"));
    match kind {
        "PullRequest" => with("pull"),
        "Issue" => with("issues"),
        "Commit" => with("commit"),
        "CheckSuite" => format!("{repo_page}/actions"),
        "Release" => format!("{repo_page}/releases"),
        "Discussion" => format!("{repo_page}/discussions"),
        // A security alert has no page of its own in the subject, so it goes to the repository's alerts.
        _ if reason == "security_alert" => format!("{repo_page}/security/dependabot"),
        _ => repo_page.to_string(),
    }
}

/// A node with no id or no repository is not a thread the inbox can show.
pub fn map_notification(node: &Value) -> Option<Notification> {
    if !node.is_object() {
        return None;
    }
    let id = node["id"].text()?;
    let repository = &node["repository"];
    let (repo, repo_page) = (repository["full_name"].text()?, repository["html_url"].text()?);
    let subject = &node["subject"];
    let kind = subject["type"].text().unwrap_or("Unknown");
    let subject_url = subject["url"].text();
    let reason = node["reason"].text().unwrap_or("");
    let number = if kind == "PullRequest" || kind == "Issue" {
        last_segment(subject_url).and_then(|last| last.parse::<i64>().ok()).filter(|number| *number > 0)
    } else {
        None
    };
    Some(Notification {
        id: id.to_string(),
        unread: node["unread"].flag() == Some(true),
        reason: reason.to_string(),
        updated_at: node["updated_at"].text().unwrap_or("").to_string(),
        title: subject["title"].text().map_or_else(|| tl("(no title)"), str::to_string),
        subject_type: kind.to_string(),
        repo: repo.to_string(),
        web_url: web_url(repo_page, kind, reason, subject_url),
        number,
    })
}

/// The notifications of one answer, the ones that cannot be read left out.
pub fn map_notifications(body: &Value) -> Vec<Notification> {
    body.items().iter().filter_map(map_notification).collect()
}

const REASONS: [(&str, &str); 13] = [
    ("approval_requested", n_("approval requested")),
    ("assign", n_("assigned to you")),
    ("author", n_("you opened it")),
    ("ci_activity", n_("CI activity")),
    ("comment", n_("new comment")),
    ("invitation", n_("invitation")),
    ("manual", n_("you subscribed")),
    ("mention", n_("mentioned you")),
    ("review_requested", n_("review requested")),
    ("security_alert", n_("security alert")),
    ("state_change", n_("state changed")),
    ("subscribed", n_("you are watching")),
    ("team_mention", n_("your team was mentioned")),
];

const TYPES: [(&str, &str); 6] = [
    ("PullRequest", n_("Pull request")),
    ("Issue", n_("Issue")),
    ("CheckSuite", n_("CI run")),
    ("Commit", n_("Commit")),
    ("Release", n_("Release")),
    ("Discussion", n_("Discussion")),
];

/// The reasons GitHub is known to give a thread, in the order of the list: the settings that leave some out offer these.
pub fn known_reasons() -> impl Iterator<Item = &'static str> {
    REASONS.iter().map(|(key, _)| *key)
}

pub fn reason_text(reason: &str) -> String {
    match REASONS.iter().find(|(key, _)| *key == reason) {
        Some((_, text)) => (*text).to_string(),
        None if reason.is_empty() => n_("notification").to_string(),
        None => reason.replace('_', " "),
    }
}

/// A type with no entry above is shown as words: "RepositoryVulnerabilityAlert" as "Repository Vulnerability Alert".
fn spaced(kind: &str) -> String {
    let mut out = String::new();
    let mut before = ' ';
    for letter in kind.chars() {
        if before.is_lowercase() && letter.is_uppercase() {
            out.push(' ');
        }
        out.push(letter);
        before = letter;
    }
    out
}

pub fn type_text(kind: &str) -> String {
    TYPES.iter().find(|(key, _)| *key == kind).map_or_else(|| spaced(kind), |(_, text)| (*text).to_string())
}

// GitHub's ids are numbers in a string: 9 comes before 10. Anything else is compared as text.
fn id_order(left: &str, right: &str) -> Ordering {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if digits(left) && digits(right) {
        let (left, right) = (left.trim_start_matches('0'), right.trim_start_matches('0'));
        return left.len().cmp(&right.len()).then_with(|| left.cmp(right));
    }
    left.cmp(right)
}

/// The latest first; the same moment goes by the id, the larger first. A time that cannot be read counts as the oldest, so the order is
/// total (a sort may refuse an order that is not).
pub fn newest_first(left: &Notification, right: &Notification) -> Ordering {
    let moment = |item: &Notification| parse_timestamp_ms(&item.updated_at).unwrap_or(i64::MIN);
    moment(right).cmp(&moment(left)).then_with(|| id_order(&right.id, &left.id))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn node(id: &str, kind: &str, url: Option<&str>) -> Value {
        json!({
            "id": id, "unread": true, "reason": "mention", "updated_at": "2026-12-16T09:00:00Z",
            "subject": {"title": "A title", "url": url, "type": kind},
            "repository": {"full_name": "acme/tool", "html_url": "https://github.com/acme/tool"},
        })
    }

    #[test]
    fn a_pull_request_and_an_issue_have_a_number_and_a_page() {
        let pull =
            map_notification(&node("1", "PullRequest", Some("https://api.github.com/repos/acme/tool/pulls/231")))
                .unwrap();
        assert_eq!((pull.number, pull.web_url.as_str()), (Some(231), "https://github.com/acme/tool/pull/231"));
        let issue =
            map_notification(&node("2", "Issue", Some("https://api.github.com/repos/acme/tool/issues/41"))).unwrap();
        assert_eq!((issue.number, issue.web_url.as_str()), (Some(41), "https://github.com/acme/tool/issues/41"));
        assert!(pull.unread && pull.reason == "mention" && pull.title == "A title" && pull.repo == "acme/tool");
    }

    #[test]
    fn the_other_kinds_go_to_the_page_that_lists_them() {
        let page = |kind: &str, url: Option<&str>| map_notification(&node("1", kind, url)).unwrap();
        assert_eq!(
            page("CheckSuite", Some("https://api.github.com/repos/acme/tool/check-suites/9")).web_url,
            "https://github.com/acme/tool/actions"
        );
        assert_eq!(
            page("Release", Some("https://api.github.com/repos/acme/tool/releases/77")).web_url,
            "https://github.com/acme/tool/releases"
        );
        assert_eq!(page("Discussion", None).web_url, "https://github.com/acme/tool/discussions");
        assert_eq!(
            page("Commit", Some("https://api.github.com/repos/acme/tool/commits/abc123")).web_url,
            "https://github.com/acme/tool/commit/abc123"
        );
        assert_eq!(page("Commit", None).web_url, "https://github.com/acme/tool");
        assert_eq!(page("Mystery", Some("https://x/1")).web_url, "https://github.com/acme/tool");
        assert_eq!(page("Discussion", None).number, None);
        assert_eq!(page("CheckSuite", Some("https://api.github.com/repos/acme/tool/check-suites/9")).number, None);
    }

    #[test]
    fn a_number_that_is_not_one_is_left_out() {
        for url in [
            Some("https://api.github.com/repos/acme/tool/pulls/abc"),
            Some("https://api.github.com/repos/acme/tool/pulls/0"),
            Some("https://api.github.com/repos/acme/tool/pulls/-3"),
            None,
        ] {
            assert_eq!(map_notification(&node("1", "PullRequest", url)).unwrap().number, None, "{url:?}");
        }
    }

    #[test]
    fn a_node_without_an_id_or_a_repository_is_dropped_and_the_rest_has_defaults() {
        assert!(map_notification(&json!({"id": "1010", "unread": true})).is_none());
        assert!(map_notification(&Value::Null).is_none());
        assert!(
            map_notification(&json!({"id": 5, "repository": {"full_name": "a/b", "html_url": "https://x"}})).is_none()
        );
        let bare = map_notification(
            &json!({"id": "7", "repository": {"full_name": "a/b", "html_url": "https://github.com/a/b"}}),
        )
        .unwrap();
        assert_eq!(
            (
                bare.title.as_str(),
                bare.subject_type.as_str(),
                bare.reason.as_str(),
                bare.updated_at.as_str(),
                bare.unread
            ),
            ("(no title)", "Unknown", "", "", false)
        );
        assert_eq!(map_notifications(&json!([null, {"id": "7", "repository": {"full_name": "a/b", "html_url": "https://github.com/a/b"}}, "text"])).len(), 1);
        assert!(map_notifications(&json!({"message": "Not Found"})).is_empty());
    }

    #[test]
    fn a_reason_and_a_type_have_words_and_an_unknown_one_is_made_readable() {
        assert_eq!(reason_text("review_requested"), "review requested");
        assert_eq!(reason_text("team_mention"), "your team was mentioned");
        assert_eq!(reason_text("some_new_reason"), "some new reason");
        assert_eq!(reason_text(""), "notification");
        assert_eq!(type_text("CheckSuite"), "CI run");
        assert_eq!(type_text("Gist"), "Gist");
    }

    #[test]
    fn a_security_alert_with_no_page_of_its_own_goes_to_the_alerts_of_the_repository() {
        let alert = |kind: &str, url: Option<&str>| {
            let mut thread = node("1", kind, url);
            thread["reason"] = json!("security_alert");
            map_notification(&thread).unwrap()
        };
        for url in [None, Some("https://api.github.com/repos/acme/tool/dependabot/alerts/3")] {
            let found = alert("RepositoryVulnerabilityAlert", url);
            assert_eq!(found.web_url, "https://github.com/acme/tool/security/dependabot");
            assert_eq!((found.number, found.reason.as_str()), (None, "security_alert"));
        }
        let pull = alert("PullRequest", Some("https://api.github.com/repos/acme/tool/pulls/8"));
        assert_eq!(pull.web_url, "https://github.com/acme/tool/pull/8");
        let other = map_notification(&node("2", "RepositoryVulnerabilityAlert", None)).unwrap();
        assert_eq!(other.web_url, "https://github.com/acme/tool", "only the reason sends a thread to the alerts");
    }

    #[test]
    fn a_type_with_no_words_of_its_own_is_spaced_and_an_acronym_is_left_whole() {
        assert_eq!(type_text("RepositoryVulnerabilityAlert"), "Repository Vulnerability Alert");
        assert_eq!(type_text("RepositoryDependabotAlertsThread"), "Repository Dependabot Alerts Thread");
        assert_eq!(type_text("APIKey"), "APIKey");
        assert_eq!(type_text("Unknown"), "Unknown");
        assert_eq!(type_text(""), "");
    }

    #[test]
    fn the_latest_comes_first_and_ids_break_a_tie_as_numbers() {
        let at = |id: &str, updated: &str| Notification {
            updated_at: updated.into(),
            id: id.into(),
            ..map_notification(&node(id, "Issue", None)).unwrap()
        };
        let mut items = [
            at("9", "2026-12-16T09:00:00Z"),
            at("10", "2026-12-16T09:00:00Z"),
            at("3", "2026-12-17T09:00:00Z"),
            at("4", "nonsense"),
            at("12", "2026-12-15T09:00:00Z"),
        ];
        items.sort_by(newest_first);
        let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["3", "10", "9", "12", "4"], "a time nobody can read is the oldest");
        assert_eq!(id_order("9", "10"), Ordering::Less);
        assert_eq!(id_order("007", "7"), Ordering::Equal);
        assert_eq!(id_order("a", "b"), Ordering::Less);
    }
}

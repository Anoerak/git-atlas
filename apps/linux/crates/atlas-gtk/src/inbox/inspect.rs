//! What the inspector shows for a thread: why it is in the inbox and, for a thread that is not a pull request, what kind it is.

use atlas_github::notification::{Notification, type_text};
use atlas_github::time::parse_timestamp_ms;
use gtk::glib;

use super::rows::reason_label;
use crate::age::absolute_text;
use crate::i18n::{n_, tr};
use crate::pull_detail::Subject;

fn sentence(item: &Notification) -> String {
    match item.reason.as_str() {
        "review_requested" => tr("Review requested from you"),
        "assign" => tr("Assigned to you"),
        "mention" => tr("You were mentioned"),
        "team_mention" => tr("Your team was mentioned"),
        "author" => tr("You opened it"),
        _ => reason_label(item),
    }
}

pub fn subject(item: &Notification, zone: &glib::TimeZone) -> Subject {
    let pull = item.subject_type == "PullRequest" && item.number.is_some();
    let facts = if pull {
        Vec::new()
    } else {
        let updated = parse_timestamp_ms(&item.updated_at).map(|ms| absolute_text(ms / 1000, zone)).unwrap_or_default();
        vec![(n_("Type"), tr(&type_text(&item.subject_type))), (n_("Updated"), updated)]
    };
    Subject {
        repo: item.repo.clone(),
        number: item.number,
        pull,
        title: Some(item.title.clone()),
        fallback: None,
        reason: Some(sentence(item)),
        facts,
        url: Some(item.web_url.clone()).filter(|url| !url.is_empty()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(kind: &str, reason: &str, number: Option<i64>) -> Notification {
        Notification {
            id: "1".into(),
            unread: true,
            reason: reason.into(),
            updated_at: "2026-12-15T16:25:00Z".into(),
            title: "Bump".into(),
            subject_type: kind.into(),
            repo: "acme/tool".into(),
            web_url: "https://github.com/acme/tool/pull/9".into(),
            number,
        }
    }

    #[test]
    fn a_pull_request_thread_is_read_and_says_why_it_is_there() {
        let found = subject(&thread("PullRequest", "review_requested", Some(9)), &glib::TimeZone::utc());
        assert!(found.pull && found.number == Some(9) && found.facts.is_empty());
        assert_eq!(found.reason.as_deref(), Some("Review requested from you"));
        assert_eq!(found.url.as_deref(), Some("https://github.com/acme/tool/pull/9"));
    }

    #[test]
    fn the_other_reasons_use_the_label_of_the_inbox() {
        let found = subject(&thread("PullRequest", "ci_activity", Some(9)), &glib::TimeZone::utc());
        assert_eq!(found.reason.as_deref(), Some("CI activity"));
    }

    #[test]
    fn any_other_thread_lists_its_type_and_when_it_was_updated() {
        let found = subject(&thread("CheckSuite", "ci_activity", None), &glib::TimeZone::utc());
        assert!(!found.pull);
        assert_eq!(found.facts, [("Type", "CI run".to_string()), ("Updated", "Tue, 15 Dec 2026, 16:25".to_string())]);
        let issue = subject(&thread("Issue", "mention", Some(12)), &glib::TimeZone::utc());
        assert!(!issue.pull && issue.number == Some(12));
        let odd = subject(&thread("PullRequest", "mention", None), &glib::TimeZone::utc());
        assert!(!odd.pull);
    }
}

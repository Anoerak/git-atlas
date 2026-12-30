//! What the user chose to see in the inbox, the day groups of the All tab, and the figures of the inbox status line.

use crate::notification::{Notification, newest_first};
use crate::time::parse_timestamp_ms;
use atlas_core::text::n_;

/// An empty list means "do not filter on this".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationView {
    pub unread_only: bool,
    /// GitHub's own "participating" filter is not fetched; this is every reason except watching a repository.
    pub participating_only: bool,
    pub reasons: Vec<String>,
    pub types: Vec<String>,
    pub repos: Vec<String>,
}

impl NotificationView {
    pub fn is_filtering(&self) -> bool {
        self.unread_only
            || self.participating_only
            || !self.reasons.is_empty()
            || !self.types.is_empty()
            || !self.repos.is_empty()
    }

    /// Within one kind of filter any value matches; across kinds all of them must.
    pub fn matches(&self, item: &Notification) -> bool {
        let any = |values: &[String], value: &str| values.is_empty() || values.iter().any(|known| known == value);
        (!self.unread_only || item.unread)
            && (!self.participating_only || item.reason != "subscribed")
            && any(&self.reasons, &item.reason)
            && any(&self.types, &item.subject_type)
            && any(&self.repos, &item.repo)
    }

    /// What matches, the latest first.
    pub fn filter(&self, items: &[Notification]) -> Vec<Notification> {
        let mut shown: Vec<Notification> = items.iter().filter(|item| self.matches(item)).cloned().collect();
        shown.sort_by(newest_first);
        shown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    Today,
    Yesterday,
    ThisWeek,
    Older,
}

impl Bucket {
    pub const ALL: [Bucket; 4] = [Bucket::Today, Bucket::Yesterday, Bucket::ThisWeek, Bucket::Older];

    pub fn title(self) -> &'static str {
        match self {
            Bucket::Today => n_("Today"),
            Bucket::Yesterday => n_("Yesterday"),
            Bucket::ThisWeek => n_("This week"),
            Bucket::Older => n_("Older"),
        }
    }
}

/// Where the day groups begin, in Unix milliseconds of the local calendar: the start of today, of yesterday and of the day six days
/// before today. The caller works them out, since days are not always 24 hours long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Days {
    pub today: i64,
    pub yesterday: i64,
    pub week: i64,
}

/// A time that cannot be read is the oldest.
pub fn bucket_of(updated_at: &str, days: Days) -> Bucket {
    match parse_timestamp_ms(updated_at) {
        Some(at) if at >= days.today => Bucket::Today,
        Some(at) if at >= days.yesterday => Bucket::Yesterday,
        Some(at) if at >= days.week => Bucket::ThisWeek,
        _ => Bucket::Older,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InboxSummary {
    pub unread: usize,
    pub total: usize,
    pub review_requested: usize,
    pub ci_failures: usize,
}

pub fn summarize_inbox(items: &[Notification]) -> InboxSummary {
    let unread = || items.iter().filter(|item| item.unread);
    InboxSummary {
        unread: unread().count(),
        total: items.len(),
        review_requested: unread().filter(|item| item.reason == "review_requested").count(),
        ci_failures: unread().filter(|item| item.reason == "ci_activity").count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, unread: bool, reason: &str, kind: &str, repo: &str, updated: &str) -> Notification {
        Notification {
            id: id.into(),
            unread,
            reason: reason.into(),
            updated_at: updated.into(),
            title: format!("thread {id}"),
            subject_type: kind.into(),
            repo: repo.into(),
            web_url: String::new(),
            number: None,
        }
    }

    fn sample() -> Vec<Notification> {
        vec![
            item("1", true, "review_requested", "PullRequest", "a/api", "2026-12-16T09:00:00Z"),
            item("2", true, "ci_activity", "CheckSuite", "a/ui", "2026-12-16T08:00:00Z"),
            item("3", false, "subscribed", "Release", "a/api", "2026-12-10T08:00:00Z"),
            item("4", false, "assign", "Issue", "a/api", "2026-12-12T08:00:00Z"),
            item("5", true, "mention", "Issue", "a/ui", "2026-12-15T08:00:00Z"),
        ]
    }

    fn ids(items: &[Notification]) -> Vec<&str> {
        items.iter().map(|item| item.id.as_str()).collect()
    }

    #[test]
    fn with_no_filter_everything_shows_and_the_latest_is_first() {
        assert_eq!(ids(&NotificationView::default().filter(&sample())), ["1", "2", "5", "4", "3"]);
        assert!(!NotificationView::default().is_filtering());
    }

    #[test]
    fn unread_and_participating_narrow_the_list() {
        let unread = NotificationView { unread_only: true, ..Default::default() };
        assert_eq!(ids(&unread.filter(&sample())), ["1", "2", "5"]);
        let taking_part = NotificationView { participating_only: true, ..Default::default() };
        assert_eq!(ids(&taking_part.filter(&sample())), ["1", "2", "5", "4"]);
        assert!(unread.is_filtering() && taking_part.is_filtering());
    }

    #[test]
    fn within_a_kind_any_value_matches_and_across_kinds_all_must() {
        let by_reason =
            NotificationView { reasons: vec!["review_requested".into(), "mention".into()], ..Default::default() };
        assert_eq!(ids(&by_reason.filter(&sample())), ["1", "5"]);
        let both = NotificationView {
            types: vec!["Issue".into(), "Release".into()],
            repos: vec!["a/api".into()],
            ..Default::default()
        };
        assert_eq!(ids(&both.filter(&sample())), ["4", "3"]);
    }

    #[test]
    fn a_time_falls_in_the_group_of_its_day() {
        let days = Days {
            today: parse_timestamp_ms("2026-12-16T00:00:00Z").unwrap(),
            yesterday: parse_timestamp_ms("2026-12-15T00:00:00Z").unwrap(),
            week: parse_timestamp_ms("2026-12-10T00:00:00Z").unwrap(),
        };
        for (at, bucket) in [
            ("2026-12-16T00:00:00Z", Bucket::Today),
            ("2026-12-17T05:00:00Z", Bucket::Today),
            ("2026-12-15T23:59:59Z", Bucket::Yesterday),
            ("2026-12-15T00:00:00Z", Bucket::Yesterday),
            ("2026-12-14T23:59:59Z", Bucket::ThisWeek),
            ("2026-12-10T00:00:00Z", Bucket::ThisWeek),
            ("2026-12-09T23:59:59Z", Bucket::Older),
            ("nonsense", Bucket::Older),
            ("", Bucket::Older),
        ] {
            assert_eq!(bucket_of(at, days), bucket, "{at}");
        }
        assert_eq!(Bucket::ALL.map(Bucket::title), ["Today", "Yesterday", "This week", "Older"]);
    }

    #[test]
    fn the_summary_counts_what_is_unread_and_why() {
        let summary = summarize_inbox(&sample());
        assert_eq!(summary, InboxSummary { unread: 3, total: 5, review_requested: 1, ci_failures: 1 });
        assert_eq!(summarize_inbox(&[]), InboxSummary::default());
    }
}

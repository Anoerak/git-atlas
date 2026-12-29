//! The lines of the inbox table: the threads in the order a column sorts by, and on the All tab a heading for each day group.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::i18n::tr;
use atlas_github::notification::{Notification, reason_text};
use atlas_github::notification_view::{Bucket, Days, bucket_of};
use atlas_github::time::parse_timestamp_ms;
use gtk::glib;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Updated,
    Unread,
    Type,
    Repository,
    Subject,
    Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub sort: Sort,
    pub ascending: bool,
}

impl Default for Order {
    fn default() -> Self {
        Self { sort: Sort::Updated, ascending: false }
    }
}

impl Order {
    /// A second click on the column that sorts turns the order around; a click on another column sorts by it, newest first for the age,
    /// unread first and A to Z for the rest.
    pub fn after_click(self, sort: Sort) -> Self {
        if self.sort == sort {
            Self { ascending: !self.ascending, ..self }
        } else {
            Self { sort, ascending: sort != Sort::Updated }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Heading { title: String, count: usize, collapsed: bool },
    Thread { item: Box<Notification>, label: String, reason: String },
}

/// "Review requested": the words for a reason with a capital.
pub fn reason_label(item: &Notification) -> String {
    let text = tr(&reason_text(&item.reason));
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn moment(item: &Notification) -> i64 {
    parse_timestamp_ms(&item.updated_at).unwrap_or(i64::MIN)
}

fn compare(left: &Notification, right: &Notification, labels: &HashMap<String, String>, sort: Sort) -> Ordering {
    let label = |item: &Notification| labels.get(&item.repo).unwrap_or(&item.repo).to_lowercase();
    match sort {
        Sort::Updated => moment(left).cmp(&moment(right)),
        Sort::Unread => (!left.unread).cmp(&!right.unread),
        Sort::Type => left.subject_type.to_lowercase().cmp(&right.subject_type.to_lowercase()),
        Sort::Repository => label(left).cmp(&label(right)),
        Sort::Subject => left.title.to_lowercase().cmp(&right.title.to_lowercase()),
        Sort::Reason => reason_label(left).to_lowercase().cmp(&reason_label(right).to_lowercase()),
    }
}

/// With `days`, the threads are grouped by day, a collapsed group keeps its heading and loses its threads, and the groups with no
/// thread are left out. Within a group, and without groups, the column sorts and ties go to the latest.
pub fn flatten(
    items: &[Notification],
    days: Option<Days>,
    collapsed: &HashSet<String>,
    labels: &HashMap<String, String>,
    order: Order,
) -> Vec<Entry> {
    let mut sorted: Vec<&Notification> = items.iter().collect();
    sorted.sort_by(|left, right| {
        let found = compare(left, right, labels, order.sort);
        (if order.ascending { found } else { found.reverse() }).then_with(|| moment(right).cmp(&moment(left)))
    });
    let line = |item: &Notification| Entry::Thread {
        item: Box::new(item.clone()),
        label: labels.get(&item.repo).cloned().unwrap_or_else(|| item.repo.clone()),
        reason: reason_label(item),
    };
    let Some(days) = days else { return sorted.into_iter().map(line).collect() };
    let mut entries = Vec::new();
    for bucket in Bucket::ALL {
        let group: Vec<&Notification> =
            sorted.iter().copied().filter(|item| bucket_of(&item.updated_at, days) == bucket).collect();
        if group.is_empty() {
            continue;
        }
        let folded = collapsed.contains(bucket.title());
        entries.push(Entry::Heading { title: bucket.title().to_string(), count: group.len(), collapsed: folded });
        if !folded {
            entries.extend(group.into_iter().map(line));
        }
    }
    entries
}

/// Where the day groups begin for the local calendar of `now`. A day is not always 24 hours, so each start is found on the calendar.
pub fn days(now: &glib::DateTime) -> Option<Days> {
    let start = glib::DateTime::new(&now.timezone(), now.year(), now.month(), now.day_of_month(), 0, 0, 0.0).ok()?;
    let millis = |at: &glib::DateTime| at.to_unix() * 1000;
    Some(Days {
        today: millis(&start),
        yesterday: millis(&start.add_days(-1).ok()?),
        week: millis(&start.add_days(-6).ok()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, unread: bool, reason: &str, kind: &str, repo: &str, title: &str, updated: &str) -> Notification {
        Notification {
            id: id.into(),
            unread,
            reason: reason.into(),
            updated_at: updated.into(),
            title: title.into(),
            subject_type: kind.into(),
            repo: repo.into(),
            web_url: String::new(),
            number: None,
        }
    }

    fn sample() -> Vec<Notification> {
        vec![
            item("1", true, "review_requested", "PullRequest", "a/api", "Fix the focus ring", "2026-12-16T09:00:00Z"),
            item("2", true, "ci_activity", "CheckSuite", "a/ui", "CI failed", "2026-12-16T08:00:00Z"),
            item("3", false, "subscribed", "Release", "a/api", "Release v2", "2026-12-10T08:00:00Z"),
            item("4", false, "assign", "Issue", "a/api", "Rename tokens", "2026-12-14T08:00:00Z"),
        ]
    }

    fn ids(entries: &[Entry]) -> Vec<&str> {
        entries
            .iter()
            .filter_map(|entry| if let Entry::Thread { item, .. } = entry { Some(item.id.as_str()) } else { None })
            .collect()
    }

    fn day_starts() -> Days {
        let at = |text| parse_timestamp_ms(text).unwrap();
        Days {
            today: at("2026-12-16T00:00:00Z"),
            yesterday: at("2026-12-15T00:00:00Z"),
            week: at("2026-12-10T00:00:00Z"),
        }
    }

    #[test]
    fn a_reason_is_worded_with_a_capital() {
        assert_eq!(reason_label(&sample()[0]), "Review requested");
        assert_eq!(reason_label(&item("9", true, "", "Issue", "a/b", "t", "")), "Notification");
    }

    #[test]
    fn without_groups_the_latest_comes_first() {
        let entries = flatten(&sample(), None, &HashSet::new(), &HashMap::new(), Order::default());
        assert_eq!(ids(&entries), ["1", "2", "4", "3"]);
        assert_eq!(entries.len(), 4);
    }

    #[test]
    fn with_groups_each_day_has_a_heading_and_a_folded_one_keeps_only_it() {
        let open = flatten(&sample(), Some(day_starts()), &HashSet::new(), &HashMap::new(), Order::default());
        let headings: Vec<(&str, usize)> = open
            .iter()
            .filter_map(|entry| {
                if let Entry::Heading { title, count, .. } = entry { Some((title.as_str(), *count)) } else { None }
            })
            .collect();
        assert_eq!(headings, [("Today", 2), ("This week", 2)], "Yesterday has nothing and has no heading");
        assert!(matches!(&open[0], Entry::Heading { title, .. } if title == "Today"));
        assert_eq!(ids(&open), ["1", "2", "4", "3"]);
        let folded = flatten(
            &sample(),
            Some(day_starts()),
            &HashSet::from(["Today".to_string()]),
            &HashMap::new(),
            Order::default(),
        );
        assert!(matches!(&folded[0], Entry::Heading { collapsed: true, count: 2, .. }));
        assert_eq!(ids(&folded), ["4", "3"]);
    }

    #[test]
    fn each_column_sorts_and_the_latest_breaks_a_tie() {
        let labels = HashMap::from([("a/api".to_string(), "api".to_string()), ("a/ui".to_string(), "ui".to_string())]);
        let by = |sort, ascending| -> Vec<String> {
            flatten(&sample(), None, &HashSet::new(), &labels, Order { sort, ascending })
                .iter()
                .filter_map(|entry| if let Entry::Thread { item, .. } = entry { Some(item.id.clone()) } else { None })
                .collect()
        };
        assert_eq!(by(Sort::Updated, true), ["3", "4", "2", "1"]);
        assert_eq!(by(Sort::Unread, true), ["1", "2", "4", "3"], "unread first, the latest first among them");
        assert_eq!(by(Sort::Unread, false), ["4", "3", "1", "2"]);
        assert_eq!(by(Sort::Type, true), ["2", "4", "1", "3"], "CheckSuite, Issue, PullRequest, Release");
        assert_eq!(by(Sort::Repository, true), ["1", "4", "3", "2"], "api (the latest first), then ui");
        assert_eq!(by(Sort::Subject, true), ["2", "1", "3", "4"], "CI failed, Fix, Release, Rename");
        assert_eq!(
            by(Sort::Reason, true),
            ["4", "2", "1", "3"],
            "Assigned, CI activity, Review requested, You are watching"
        );
    }

    #[test]
    fn a_click_turns_the_order_around_or_picks_a_column_with_its_own_first_direction() {
        let start = Order::default();
        assert_eq!(start.after_click(Sort::Updated), Order { sort: Sort::Updated, ascending: true });
        assert_eq!(start.after_click(Sort::Unread), Order { sort: Sort::Unread, ascending: true });
        assert_eq!(
            start.after_click(Sort::Reason).after_click(Sort::Reason),
            Order { sort: Sort::Reason, ascending: false }
        );
    }

    #[test]
    fn the_day_groups_begin_at_midnight_of_the_local_calendar_even_when_a_day_is_short() {
        let utc = glib::DateTime::new(&glib::TimeZone::utc(), 2026, 12, 16, 15, 30, 0.0).unwrap();
        let found = days(&utc).unwrap();
        assert_eq!(
            (found.today, found.yesterday, found.week),
            (
                parse_timestamp_ms("2026-12-16T00:00:00Z").unwrap(),
                parse_timestamp_ms("2026-12-15T00:00:00Z").unwrap(),
                parse_timestamp_ms("2026-12-10T00:00:00Z").unwrap()
            )
        );
        // Paris moved its clocks on 29 March 2026: that day lasted 23 hours, so yesterday is not 24 hours before today.
        let Some(paris) = glib::TimeZone::from_identifier(Some("Europe/Paris")) else { return };
        let spring = glib::DateTime::new(&paris, 2026, 3, 30, 12, 0, 0.0).unwrap();
        let found = days(&spring).unwrap();
        assert_eq!(found.today, parse_timestamp_ms("2026-03-29T22:00:00Z").unwrap());
        assert_eq!(found.yesterday, parse_timestamp_ms("2026-03-28T23:00:00Z").unwrap());
        assert_eq!(found.today - found.yesterday, 23 * 3_600_000);
    }
}

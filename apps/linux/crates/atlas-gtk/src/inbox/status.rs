//! What the status line says on the inbox page: unread and the total first, then what is asked of the user, then when it was read.

use atlas_github::notification_view::InboxSummary;

use crate::i18n::{tr_f, tr_nf};
use crate::pulls::status::{Item, Tone, item, narrow, refreshed_text};

/// The counts that are zero are left out, except the unread and the total. An error stays on the line while the old list is shown.
pub fn plan(summary: &InboxSummary, refreshed: Option<i64>, now: i64, host: &str, error: Option<&str>) -> Vec<Item> {
    let mut items = vec![
        item(Tone::Plain, tr_f!("{count} unread", count = summary.unread)),
        item(Tone::Plain, tr_nf!("{count} notification", "{count} notifications", summary.total)),
    ];
    if summary.review_requested > 0 {
        items.push(item(Tone::Caution, tr_f!("{count} review requested", count = summary.review_requested)));
    }
    if summary.ci_failures > 0 {
        items.push(item(Tone::Caution, tr_nf!("{count} CI failure", "{count} CI failures", summary.ci_failures)));
    }
    items.push(narrow(refreshed_text(refreshed, now)));
    if !host.is_empty() {
        items.push(narrow(host));
    }
    if let Some(error) = error {
        items.push(item(Tone::Caution, error));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(items: &[Item]) -> Vec<&str> {
        items.iter().map(|item| item.text.as_str()).collect()
    }

    #[test]
    fn the_unread_and_the_total_always_show_and_the_other_counts_only_when_there_are_some() {
        let quiet = InboxSummary::default();
        assert_eq!(
            words(&plan(&quiet, None, 0, "github.com", None)),
            ["0 unread", "0 notifications", "not refreshed yet", "github.com"]
        );
        let busy = InboxSummary { unread: 3, total: 7, review_requested: 1, ci_failures: 2 };
        assert_eq!(
            words(&plan(&busy, Some(100), 130, "github.com", None)),
            ["3 unread", "7 notifications", "1 review requested", "2 CI failures", "refreshed just now", "github.com"]
        );
        let one = InboxSummary { unread: 1, total: 1, review_requested: 0, ci_failures: 1 };
        assert_eq!(words(&plan(&one, Some(0), 0, "", None))[..3], ["1 unread", "1 notification", "1 CI failure"]);
    }

    #[test]
    fn an_error_comes_last_and_is_a_caution_and_a_narrow_window_drops_the_age_and_the_host() {
        let items = plan(&InboxSummary::default(), Some(0), 0, "github.com", Some("Could not reach GitHub"));
        assert_eq!(items.last().map(|item| (item.tone, item.narrow)), Some((Tone::Caution, false)));
        assert_eq!(
            items.iter().filter(|item| item.narrow).map(|item| item.text.as_str()).collect::<Vec<_>>(),
            ["refreshed just now", "github.com"]
        );
    }
}

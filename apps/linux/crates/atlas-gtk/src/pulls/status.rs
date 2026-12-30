//! What the status line of the pull request window says: the counts first, then when the list was read and from where.

use crate::i18n::{tr, tr_f, tr_nf};
use atlas_github::attention::PullsSummary;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Caution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub tone: Tone,
    pub text: String,
    /// What a narrow window drops: when it was read and from where.
    pub narrow: bool,
}

/// "refreshed just now", "refreshed 3 min ago", "refreshed 2 h ago", "refreshed 4 d ago". `refreshed` and `now` are Unix seconds.
pub fn refreshed_text(refreshed: Option<i64>, now: i64) -> String {
    let Some(at) = refreshed else { return tr("not refreshed yet") };
    let seconds = (now - at).max(0);
    match seconds {
        0..60 => tr("refreshed just now"),
        60..3600 => tr_f!("refreshed {minutes} min ago", minutes = seconds / 60),
        3600..86_400 => tr_f!("refreshed {hours} h ago", hours = seconds / 3600),
        _ => tr_f!("refreshed {days} d ago", days = seconds / 86_400),
    }
}

pub(crate) fn item(tone: Tone, text: impl Into<String>) -> Item {
    Item { tone, text: text.into(), narrow: false }
}

pub(crate) fn narrow(text: impl Into<String>) -> Item {
    Item { narrow: true, ..item(Tone::Plain, text) }
}

/// The counts that are zero are left out, except the number of open pull requests. An error stays on the line while the old list is shown.
pub fn plan(summary: &PullsSummary, refreshed: Option<i64>, now: i64, host: &str, error: Option<&str>) -> Vec<Item> {
    let mut items = vec![item(Tone::Plain, tr_f!("{count} open", count = summary.open))];
    if summary.need_you > 0 {
        items.push(item(Tone::Caution, tr_f!("{count} need you", count = summary.need_you)));
    }
    if summary.failing > 0 {
        items.push(item(
            Tone::Caution,
            tr_nf!("{count} of yours is failing", "{count} of yours are failing", summary.failing),
        ));
    }
    if summary.changes_requested > 0 {
        items.push(item(
            Tone::Caution,
            tr_nf!("{count} has changes requested", "{count} have changes requested", summary.changes_requested),
        ));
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
    fn the_age_of_the_list_is_worded_in_minutes_hours_and_days() {
        let now = 1_800_000_000;
        assert_eq!(refreshed_text(None, now), "not refreshed yet");
        for (back, text) in [
            (0, "refreshed just now"),
            (59, "refreshed just now"),
            (60, "refreshed 1 min ago"),
            (3599, "refreshed 59 min ago"),
            (3600, "refreshed 1 h ago"),
            (86_399, "refreshed 23 h ago"),
            (86_400, "refreshed 1 d ago"),
            (-30, "refreshed just now"),
        ] {
            assert_eq!(refreshed_text(Some(now - back), now), text, "{back}");
        }
    }

    #[test]
    fn counts_that_are_zero_are_left_out_and_the_words_agree_with_the_number() {
        let quiet = PullsSummary { open: 0, need_you: 0, failing: 0, changes_requested: 0 };
        assert_eq!(words(&plan(&quiet, None, 0, "github.com", None)), ["0 open", "not refreshed yet", "github.com"]);
        let busy = PullsSummary { open: 7, need_you: 3, failing: 1, changes_requested: 2 };
        assert_eq!(
            words(&plan(&busy, Some(100), 130, "github.com", None)),
            [
                "7 open",
                "3 need you",
                "1 of yours is failing",
                "2 have changes requested",
                "refreshed just now",
                "github.com"
            ]
        );
        let one = PullsSummary { open: 1, need_you: 1, failing: 2, changes_requested: 1 };
        assert_eq!(
            words(&plan(&one, Some(0), 0, "", None))[2..4],
            ["2 of yours are failing", "1 has changes requested"]
        );
    }

    #[test]
    fn an_error_comes_last_and_is_a_caution() {
        let items = plan(&PullsSummary::default(), Some(0), 0, "github.com", Some("Could not reach GitHub"));
        assert_eq!(
            items.last(),
            Some(&Item { tone: Tone::Caution, text: "Could not reach GitHub".into(), narrow: false })
        );
        assert_eq!(
            items.iter().filter(|item| item.narrow).map(|item| item.text.as_str()).collect::<Vec<_>>(),
            ["refreshed just now", "github.com"]
        );
        assert_eq!(items.iter().filter(|item| item.tone == Tone::Caution).count(), 1);
    }
}

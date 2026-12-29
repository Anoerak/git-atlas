//! What the preview in the Notch pane shows. The words are the ones the activities have (`atlas_github::activity_build`); the numbers
//! and names in them are made up. Pure: the widget in `notch_preview` only draws what is decided here.

use atlas_github::activity::Kind;

use crate::i18n::n_;
use crate::icons;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Alert,
    Running,
    Info,
    Success,
}

impl Tint {
    pub fn class(self) -> &'static str {
        match self {
            Self::Alert => "tint-alert",
            Self::Running => "tint-running",
            Self::Info => "tint-info",
            Self::Success => "tint-success",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub kind: Kind,
    pub icon: &'static str,
    pub tint: Tint,
    pub count: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    /// Whether the system banner has a line for this one (see the Notifications pane).
    pub banner: bool,
}

const fn sample(
    kind: Kind,
    icon: &'static str,
    tint: Tint,
    count: &'static str,
    title: &'static str,
    subtitle: &'static str,
    banner: bool,
) -> Sample {
    Sample { kind, icon, tint, count, title, subtitle, banner }
}

/// The count at rest: what needs the user, as the widget shows it beside the icon.
pub const NEEDS: u32 = 3;

const ALL: [Sample; 8] = [
    sample(Kind::Operation, icons::BRANCH, Tint::Alert, "2", n_("Rebase stopped"), n_("feature/x onto main"), true),
    sample(Kind::Push, icons::PUSH, Tint::Info, "", n_("Pushing"), n_("main to origin"), false),
    sample(Kind::Sync, icons::FETCH, Tint::Info, "", n_("Fetching"), n_("from origin"), false),
    sample(
        Kind::Checks,
        "view-refresh-symbolic",
        Tint::Running,
        "2/5",
        n_("Checks running"),
        n_("#42 Add the bucket"),
        false,
    ),
    sample(
        Kind::Checks,
        "dialog-error-symbolic",
        Tint::Alert,
        "3/5",
        n_("Checks failing"),
        n_("#42 Add the bucket"),
        true,
    ),
    sample(
        Kind::Checks,
        "emblem-ok-symbolic",
        Tint::Success,
        "5/5",
        n_("Checks passed"),
        n_("#42 Add the bucket"),
        false,
    ),
    sample(Kind::Merged, icons::BRANCH, Tint::Success, "", n_("Merged"), n_("#41 into main"), true),
    sample(
        Kind::ReviewRequested,
        "avatar-default-symbolic",
        Tint::Info,
        "",
        n_("Review requested"),
        n_("devon asked for #7"),
        true,
    ),
];

/// The samples of the kinds that are on, in the order of the list in the pane.
pub fn samples(shown: &[Kind]) -> Vec<Sample> {
    ALL.into_iter().filter(|sample| shown.contains(&sample.kind)).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub enum Bar<'a> {
    /// The widget is off: nothing of it in the bar.
    Hidden,
    /// No activity: the icon and the count of what needs the user.
    Rest,
    /// The one that speaks, and the next beside it as an icon and a count.
    Pill { left: &'a Sample, right: Option<&'a Sample> },
}

/// The bar at one step of the preview, which goes through the samples one after the other.
pub fn bar(widget: bool, samples: &[Sample], step: usize) -> Bar<'_> {
    if !widget {
        return Bar::Hidden;
    }
    match samples.len() {
        0 => Bar::Rest,
        1 => Bar::Pill { left: &samples[0], right: None },
        n => Bar::Pill { left: &samples[step % n], right: Some(&samples[(step + 1) % n]) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_github::activity::ALL_KINDS;

    #[test]
    fn every_kind_has_a_sample_and_checks_have_three() {
        for kind in ALL_KINDS {
            assert!(ALL.iter().any(|sample| sample.kind == kind), "{kind:?}");
        }
        assert_eq!(ALL.iter().filter(|sample| sample.kind == Kind::Checks).count(), 3);
    }

    #[test]
    fn the_samples_are_those_of_the_kinds_that_are_on_in_the_order_of_the_list() {
        assert!(samples(&[]).is_empty());
        let only: Vec<Kind> = samples(&[Kind::Merged, Kind::Push]).iter().map(|sample| sample.kind).collect();
        assert_eq!(only, [Kind::Push, Kind::Merged]);
        assert_eq!(samples(&ALL_KINDS).len(), ALL.len());
    }

    #[test]
    fn the_bar_is_hidden_with_the_widget_off_at_rest_with_nothing_on_and_a_pill_otherwise() {
        let none: Vec<Sample> = Vec::new();
        assert_eq!(bar(false, &samples(&ALL_KINDS), 0), Bar::Hidden);
        assert_eq!(bar(true, &none, 5), Bar::Rest);
        let one = samples(&[Kind::Push]);
        assert!(matches!(bar(true, &one, 3), Bar::Pill { left, right: None } if left.kind == Kind::Push));
        let two = samples(&[Kind::Push, Kind::Sync]);
        assert!(
            matches!(bar(true, &two, 0), Bar::Pill { left, right: Some(right) } if left.kind == Kind::Push && right.kind == Kind::Sync)
        );
        // The step wraps, and the next of the last is the first.
        assert!(
            matches!(bar(true, &two, 3), Bar::Pill { left, right: Some(right) } if left.kind == Kind::Sync && right.kind == Kind::Push)
        );
    }

    #[test]
    fn a_banner_is_for_what_the_notifications_pane_says_has_one() {
        let with: Vec<(Kind, &str)> =
            ALL.iter().filter(|sample| sample.banner).map(|sample| (sample.kind, sample.title)).collect();
        assert_eq!(
            with,
            [
                (Kind::Operation, "Rebase stopped"),
                (Kind::Checks, "Checks failing"),
                (Kind::Merged, "Merged"),
                (Kind::ReviewRequested, "Review requested")
            ]
        );
    }
}

//! How a pull request is drawn in a row: the icon and the colour class of its state and of its checks, and the widths of the columns.

use atlas_github::pull_request::{ChecksState, PullRequest};
use atlas_github::pull_request_state::PrState;

use crate::i18n::{tr, tr_f, trc};
use crate::icons;

pub const NUMBER_WIDTH: i32 = 64;
pub const AVATAR_SIDE: i32 = 18;
pub const REPO_WIDTH: i32 = 150;
pub const REVIEW_WIDTH: i32 = 132;
pub const CHECKS_WIDTH: i32 = 84;
pub const UPDATED_WIDTH: i32 = 64;
pub const ICON_SIZE: i32 = 14;

/// The word of a pull request's state in the language of the system. "Open" is also a button, which is another word in most languages.
pub fn state_word(word: &str) -> String {
    if word == "Open" { trc("state", "Open") } else { tr(word) }
}

/// The icon, the colour class and the short word of a state.
pub fn state_look(state: PrState) -> (&'static str, &'static str, &'static str) {
    match state {
        PrState::Draft => ("document-edit-symbolic", "draft", state.short()),
        PrState::Waiting => ("preferences-system-time-symbolic", "waiting", state.short()),
        PrState::ChangesRequested => ("list-remove-symbolic", "changes", state.short()),
        PrState::Approved => ("object-select-symbolic", "approved", state.short()),
        PrState::Open => (icons::BRANCH, "open", state.short()),
    }
}

/// The icon (none without checks) and the colour class of the checks.
pub fn checks_look(checks: ChecksState) -> (Option<&'static str>, &'static str) {
    match checks {
        ChecksState::Success => (Some("object-select-symbolic"), "success"),
        ChecksState::Failure => (Some("dialog-error-symbolic"), "failure"),
        ChecksState::Pending => (Some("content-loading-symbolic"), "pending"),
        ChecksState::None => (None, "none"),
    }
}

/// "3/5": the checks that passed out of all of them; empty when GitHub sent no counts.
pub fn counts_text(pr: &PullRequest) -> String {
    match pr.check_counts {
        Some(counts) if counts.passed + counts.failed + counts.pending > 0 => {
            format!("{}/{}", counts.passed, counts.passed + counts.failed + counts.pending)
        }
        _ => String::new(),
    }
}

/// The words of a group heading. The English upper case title is what the groups are told apart by; what is shown is its translation.
pub fn heading_text(title: &str) -> String {
    let shown = match title {
        "MY PULL REQUESTS" => tr("My pull requests"),
        "MY PULL REQUESTS NEEDING ATTENTION" => tr("My pull requests needing attention"),
        "WAITING FOR MY REVIEW" => tr("Waiting for my review"),
        "WAITING ON OTHERS" => tr("Waiting on others"),
        "DRAFTS" => tr("Drafts"),
        other => match other
            .strip_prefix("NO UPDATES FOR ")
            .and_then(|rest| rest.strip_suffix("+ DAYS"))
            .and_then(|days| days.parse::<u32>().ok())
        {
            Some(days) => tr_f!("No updates for {days}+ days", days = days),
            None => return other.to_string(),
        },
    };
    shown.to_uppercase()
}

#[cfg(test)]
mod tests {
    use atlas_github::pull_request::{CheckCounts, MergeableState, ReviewState};

    use super::*;

    fn pr(counts: Option<CheckCounts>) -> PullRequest {
        PullRequest {
            number: 1,
            title: String::new(),
            url: String::new(),
            repo: "a/b".into(),
            is_draft: false,
            created_at: String::new(),
            updated_at: String::new(),
            author: "mira-k".into(),
            author_is_bot: false,
            branch: String::new(),
            is_cross_repository: false,
            labels: vec![],
            mergeable: MergeableState::Mergeable,
            checks: ChecksState::None,
            check_counts: counts,
            review: ReviewState::None,
            has_pending_review_requests: false,
            author_avatar: None,
        }
    }

    #[test]
    fn the_counts_are_passed_over_all_and_empty_when_there_are_none() {
        assert_eq!(counts_text(&pr(Some(CheckCounts { passed: 3, failed: 1, pending: 1 }))), "3/5");
        assert_eq!(counts_text(&pr(Some(CheckCounts { passed: 0, failed: 0, pending: 0 }))), "");
        assert_eq!(counts_text(&pr(None)), "");
    }

    #[test]
    fn every_state_has_its_own_class_and_word() {
        let looks: Vec<_> = PrState::ALL.iter().map(|state| state_look(*state)).collect();
        for (index, look) in looks.iter().enumerate() {
            assert!(looks.iter().skip(index + 1).all(|other| other.1 != look.1 && other.2 != look.2));
        }
        assert_eq!(checks_look(ChecksState::None).0, None);
    }
}

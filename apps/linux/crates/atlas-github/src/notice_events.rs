//! What the notices are made of: something happened, once. Port of activity-events.swift, without its push tracker: the macOS app never
//! turns a finished push into a notice, only into a faster check of the pull requests.

use std::collections::{HashMap, HashSet};

use atlas_core::operation::OperationKind;
use atlas_core::status::ParsedStatus;

use crate::pull_detail::PullRequestDetail;
use crate::pull_request::{ChecksState, PullRequest};
use crate::sections::{SectionId, SectionMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeEvent {
    OperationStopped {
        repo_name: String,
        repo_path: String,
        kind: OperationKind,
        files: usize,
        step: Option<u32>,
        total: Option<u32>,
        branch: Option<String>,
    },
    ReviewRequested(PullRequest),
    ChecksFailed(PullRequest),
    /// Every check of a pull request of his has passed. Shown in the notch for a few seconds; it is not announced as a notification.
    ChecksPassed(PullRequest),
    Merged(PullRequestDetail),
    PushFinished {
        repo_name: String,
        repo_path: Option<String>,
        branch: Option<String>,
        remote: Option<String>,
        commits: usize,
    },
}

/// What the trackers watch in a load: his own open pull requests (the ones he wrote, drafts too) and the ones waiting for his review.
pub fn watched(sections: &SectionMap) -> (Vec<PullRequest>, Vec<PullRequest>) {
    let mine = sections.prs(SectionId::Mine).iter().chain(sections.prs(SectionId::Drafts)).cloned().collect();
    (mine, sections.prs(SectionId::Review).to_vec())
}

/// What a load of the pull requests changed since the one before.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PullChanges {
    pub events: Vec<NoticeEvent>,
    /// Pull requests of yours that left the open list: the caller looks each one up to see whether it was merged.
    pub gone: Vec<PullRequest>,
}

/// Compares each load of the pull requests with the last. The first load only remembers, so a restart announces nothing old.
#[derive(Debug, Default)]
pub struct PullTracker {
    primed: bool,
    review: HashSet<String>,
    mine: HashMap<String, PullRequest>,
}

impl PullTracker {
    pub fn update(&mut self, mine: &[PullRequest], review: &[PullRequest]) -> PullChanges {
        let before_review = std::mem::replace(&mut self.review, review.iter().map(|pr| pr.url.clone()).collect());
        let before_mine =
            std::mem::replace(&mut self.mine, mine.iter().map(|pr| (pr.url.clone(), pr.clone())).collect());
        if !std::mem::replace(&mut self.primed, true) {
            return PullChanges::default();
        }
        let mut events: Vec<NoticeEvent> = review
            .iter()
            .filter(|pr| !before_review.contains(&pr.url))
            .map(|pr| NoticeEvent::ReviewRequested(pr.clone()))
            .collect();
        for pr in mine {
            let before = before_mine.get(&pr.url).map(|before| before.checks);
            if before.is_some_and(|before| before != ChecksState::Failure) && pr.checks == ChecksState::Failure {
                events.push(NoticeEvent::ChecksFailed(pr.clone()));
            }
            if before.is_some_and(|before| before != ChecksState::Success) && pr.checks == ChecksState::Success {
                events.push(NoticeEvent::ChecksPassed(pr.clone()));
            }
        }
        let mut gone: Vec<PullRequest> =
            before_mine.into_values().filter(|pr| !self.mine.contains_key(&pr.url)).collect();
        gone.sort_by(|a, b| a.url.cmp(&b.url));
        PullChanges { events, gone }
    }

    /// Forgets everything, as after a sign-out: the next load only remembers.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Announces an operation once, when it stops with files in conflict. One that was already there when the repository was first seen is
/// not news.
#[derive(Debug, Default)]
pub struct OperationTracker {
    seen: HashMap<String, Option<OperationKind>>,
}

impl OperationTracker {
    pub fn update(&mut self, repo_name: &str, repo_path: &str, status: &ParsedStatus) -> Option<NoticeEvent> {
        let before = self.seen.insert(repo_path.to_string(), status.operation)?;
        let kind = status.operation.filter(|kind| !status.conflicted.is_empty() && before != Some(*kind))?;
        Some(NoticeEvent::OperationStopped {
            repo_name: repo_name.to_string(),
            repo_path: repo_path.to_string(),
            kind,
            files: status.conflicted.len(),
            step: status.rebase.as_ref().map(|rebase| rebase.step),
            total: status.rebase.as_ref().map(|rebase| rebase.total),
            branch: status.branch.clone(),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use atlas_core::status::{ChangeStatus, FileChange};

    use super::*;
    use crate::pull_request::MergeableState;
    use crate::pull_request::ReviewState;

    fn status(operation: Option<OperationKind>, conflicted: &[&str]) -> ParsedStatus {
        ParsedStatus {
            branch: Some("feature/x".into()),
            operation,
            conflicted: conflicted
                .iter()
                .map(|path| FileChange {
                    path: path.to_string(),
                    old_path: None,
                    status: ChangeStatus::U,
                    additions: None,
                    deletions: None,
                })
                .collect(),
            ..ParsedStatus::default()
        }
    }

    pub fn pull(number: i64, checks: ChecksState) -> PullRequest {
        PullRequest {
            number,
            title: format!("Title {number}"),
            url: format!("https://github.com/o/r/pull/{number}"),
            repo: "o/r".into(),
            is_draft: false,
            created_at: "2026-12-15T10:00:00Z".into(),
            updated_at: "2026-12-15T10:00:00Z".into(),
            author: "devon".into(),
            author_is_bot: false,
            branch: format!("b{number}"),
            is_cross_repository: false,
            labels: vec![],
            mergeable: MergeableState::Unknown,
            checks,
            check_counts: None,
            review: ReviewState::None,
            has_pending_review_requests: false,
            author_avatar: None,
        }
    }

    #[test]
    fn the_first_load_only_remembers() {
        let mut tracker = PullTracker::default();
        assert_eq!(
            tracker.update(&[pull(1, ChecksState::Success)], &[pull(9, ChecksState::Success)]),
            PullChanges::default()
        );
    }

    #[test]
    fn a_new_review_request_is_an_event_once() {
        let mut tracker = PullTracker::default();
        tracker.update(&[], &[pull(9, ChecksState::Success)]);
        let second = tracker.update(&[], &[pull(9, ChecksState::Success), pull(10, ChecksState::Success)]);
        assert_eq!(second.events, vec![NoticeEvent::ReviewRequested(pull(10, ChecksState::Success))]);
        assert!(
            tracker.update(&[], &[pull(9, ChecksState::Success), pull(10, ChecksState::Success)]).events.is_empty()
        );
    }

    #[test]
    fn checks_turning_failing_are_an_event_once() {
        let mut tracker = PullTracker::default();
        tracker.update(&[pull(1, ChecksState::Pending)], &[]);
        assert_eq!(
            tracker.update(&[pull(1, ChecksState::Failure)], &[]).events,
            vec![NoticeEvent::ChecksFailed(pull(1, ChecksState::Failure))]
        );
        assert!(tracker.update(&[pull(1, ChecksState::Failure)], &[]).events.is_empty());
    }

    #[test]
    fn checks_turning_green_are_an_event_once_whether_they_were_running_or_failing() {
        let mut tracker = PullTracker::default();
        tracker
            .update(&[pull(1, ChecksState::Pending), pull(2, ChecksState::Failure), pull(3, ChecksState::None)], &[]);
        let events = tracker
            .update(&[pull(1, ChecksState::Success), pull(2, ChecksState::Success), pull(3, ChecksState::Success)], &[])
            .events;
        let numbers: Vec<i64> =
            events.iter().map(|event| if let NoticeEvent::ChecksPassed(pr) = event { pr.number } else { 0 }).collect();
        assert_eq!(numbers, [1, 2, 3]);
        let again = tracker
            .update(&[pull(1, ChecksState::Success), pull(2, ChecksState::Success), pull(3, ChecksState::Success)], &[])
            .events;
        assert!(again.is_empty(), "green stays green without a second event");
    }

    #[test]
    fn a_pull_request_that_appears_green_or_stays_green_is_not_an_event() {
        let mut tracker = PullTracker::default();
        tracker.update(&[pull(1, ChecksState::Success)], &[]);
        assert!(tracker.update(&[pull(1, ChecksState::Success), pull(2, ChecksState::Success)], &[]).events.is_empty());
    }

    #[test]
    fn a_pull_request_that_appears_with_failing_checks_is_not_an_event() {
        let mut tracker = PullTracker::default();
        tracker.update(&[], &[]);
        assert!(
            tracker.update(&[pull(1, ChecksState::Failure)], &[]).events.is_empty(),
            "there was no earlier state to turn from"
        );
    }

    #[test]
    fn a_pull_request_that_left_the_open_list_is_reported_for_a_lookup_in_order_of_address() {
        let mut tracker = PullTracker::default();
        tracker.update(
            &[pull(3, ChecksState::Success), pull(1, ChecksState::Success), pull(2, ChecksState::Success)],
            &[],
        );
        let result = tracker.update(&[pull(2, ChecksState::Success)], &[]);
        assert_eq!(result.gone.iter().map(|pr| pr.number).collect::<Vec<_>>(), [1, 3]);
        assert!(result.events.is_empty());
    }

    #[test]
    fn a_reset_makes_the_next_load_only_remember_again() {
        let mut tracker = PullTracker::default();
        tracker.update(&[], &[]);
        tracker.reset();
        assert_eq!(
            tracker.update(&[], &[pull(5, ChecksState::Success)]),
            PullChanges::default(),
            "another account's lists are not news"
        );
    }

    #[test]
    fn an_operation_is_announced_when_it_stops_and_not_when_it_was_there_at_launch() {
        let mut tracker = OperationTracker::default();
        assert_eq!(tracker.update("r", "/r", &status(Some(OperationKind::Rebase), &["a"])), None);
        assert_eq!(tracker.update("r", "/r", &status(None, &[])), None);
        let stopped = tracker.update("r", "/r", &status(Some(OperationKind::Merge), &["a", "b"]));
        assert_eq!(
            stopped,
            Some(NoticeEvent::OperationStopped {
                repo_name: "r".into(),
                repo_path: "/r".into(),
                kind: OperationKind::Merge,
                files: 2,
                step: None,
                total: None,
                branch: Some("feature/x".into())
            })
        );
        assert_eq!(
            tracker.update("r", "/r", &status(Some(OperationKind::Merge), &["a"])),
            None,
            "the same operation with fewer files is not news"
        );
        assert_eq!(
            tracker.update("other", "/o", &status(Some(OperationKind::Merge), &["a"])),
            None,
            "another repository starts with what it has"
        );
    }

    #[test]
    fn an_operation_without_a_conflict_is_not_announced() {
        let mut tracker = OperationTracker::default();
        tracker.update("r", "/r", &status(None, &[]));
        assert_eq!(tracker.update("r", "/r", &status(Some(OperationKind::Rebase), &[])), None);
    }
}

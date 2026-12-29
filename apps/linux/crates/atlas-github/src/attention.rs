//! What is waiting for the user, counted once however many places mention it, and the figures of the pull request status line.

use std::collections::HashSet;

use crate::notification::Notification;
use crate::pull_request::{ChecksState, ReviewState};
use crate::pull_request_state::needs_attention;
use crate::sections::{SectionId, SectionMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Attention {
    pub total: usize,
    /// Pull requests someone asked me to review.
    pub review_requests: usize,
    /// My own open pull requests with failing checks, requested changes or a merge conflict.
    pub needs_attention: usize,
    /// Unread notifications that are not about one of the pull requests above.
    pub other_unread: usize,
}

/// An unread notification, as far as the count needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadThread {
    pub id: String,
    pub repo: String,
    pub number: Option<i64>,
}

/// The unread ones of the inbox, as the count needs them.
pub fn unread_threads(items: &[Notification]) -> Vec<UnreadThread> {
    items
        .iter()
        .filter(|item| item.unread)
        .map(|item| UnreadThread { id: item.id.clone(), repo: item.repo.clone(), number: item.number })
        .collect()
}

// Pull requests and issues share one number sequence per repository, so this names a thread uniquely.
fn thread_key(repo: &str, number: i64) -> String {
    format!("{repo}#{number}")
}

/// A review request is both a pull request to review and a notification about it, so the notification is not counted again.
pub fn summarize_attention(sections: Option<&SectionMap>, unread: &[UnreadThread]) -> Attention {
    let review = sections.map_or(&[][..], |sections| sections.prs(SectionId::Review));
    let attention: Vec<_> = sections
        .map_or(&[][..], |sections| sections.prs(SectionId::Mine))
        .iter()
        .filter(|pr| needs_attention(pr))
        .collect();
    let counted: HashSet<String> =
        review.iter().chain(attention.iter().copied()).map(|pr| thread_key(&pr.repo, pr.number)).collect();
    let mut others = HashSet::new();
    for item in unread {
        let key =
            item.number.map_or_else(|| format!("notification:{}", item.id), |number| thread_key(&item.repo, number));
        if !counted.contains(&key) {
            others.insert(key);
        }
    }
    Attention {
        total: counted.len() + others.len(),
        review_requests: review.len(),
        needs_attention: attention.len(),
        other_unread: others.len(),
    }
}

/// What the status line of the pull request window says: counts first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PullsSummary {
    pub open: usize,
    pub need_you: usize,
    pub failing: usize,
    pub changes_requested: usize,
}

impl PullsSummary {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

pub fn summarize_pulls(sections: Option<&SectionMap>, attention: &Attention) -> PullsSummary {
    let Some(sections) = sections else { return PullsSummary::default() };
    let mine = sections.prs(SectionId::Mine);
    PullsSummary {
        open: [SectionId::Review, SectionId::Mine, SectionId::Old, SectionId::Drafts]
            .iter()
            .map(|id| sections.prs(*id).len())
            .sum(),
        need_you: attention.review_requests + attention.needs_attention,
        failing: mine.iter().filter(|pr| pr.checks == ChecksState::Failure).count(),
        changes_requested: mine.iter().filter(|pr| pr.review == ReviewState::ChangesRequested).count(),
    }
}

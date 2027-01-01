use crate::pull_request::{ChecksState, MergeableState, PullRequest, ReviewState};
use atlas_core::text::n_;

/// Where a pull request is in its life, which is what the row icon shows. Checks and conflicts are separate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrState {
    Draft,
    Waiting,
    ChangesRequested,
    Approved,
    Open,
}

impl PrState {
    pub const ALL: [Self; 5] = [Self::Draft, Self::Waiting, Self::ChangesRequested, Self::Approved, Self::Open];

    /// The name the other apps use for it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Waiting => "waiting",
            Self::ChangesRequested => "changesRequested",
            Self::Approved => "approved",
            Self::Open => "open",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.key() == key)
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Draft => n_("Draft"),
            Self::Waiting => n_("Waiting for review"),
            Self::ChangesRequested => n_("Changes requested"),
            Self::Approved => n_("Approved"),
            // No `n_`: the window translates this one with the "state" context, apart from the "Open" buttons.
            Self::Open => "Open",
        }
    }

    /// The short word of the review column.
    pub fn short(self) -> &'static str {
        match self {
            Self::Draft => n_("Draft"),
            Self::Waiting => n_("Waiting"),
            Self::ChangesRequested => n_("Changes"),
            Self::Approved => n_("Approved"),
            Self::Open => "Open",
        }
    }
}

/// A draft is not up for review yet, so it comes first. "Open" is a pull request nobody was asked to review.
pub fn pr_state(pr: &PullRequest) -> PrState {
    if pr.is_draft {
        PrState::Draft
    } else if pr.review == ReviewState::ChangesRequested {
        PrState::ChangesRequested
    } else if pr.review == ReviewState::Approved {
        PrState::Approved
    } else if pr.review == ReviewState::Required || pr.has_pending_review_requests {
        PrState::Waiting
    } else {
        PrState::Open
    }
}

/// Something the author or a reviewer has to act on: a red build, a change request or a merge conflict.
pub fn needs_attention(pr: &PullRequest) -> bool {
    pr.checks == ChecksState::Failure
        || pr.review == ReviewState::ChangesRequested
        || pr.mergeable == MergeableState::Conflicting
}

pub fn checks_text(checks: ChecksState) -> &'static str {
    match checks {
        ChecksState::Failure => "checks failing",
        ChecksState::Pending => "checks running",
        ChecksState::Success => "checks passing",
        ChecksState::None => "no checks",
    }
}

pub fn review_text(review: ReviewState) -> &'static str {
    match review {
        ReviewState::Approved => n_("Approved"),
        ReviewState::ChangesRequested => n_("Changes requested"),
        ReviewState::Required => n_("Review required"),
        ReviewState::None => n_("No review yet"),
    }
}

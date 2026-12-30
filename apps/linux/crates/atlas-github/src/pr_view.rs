use crate::pull_request::{ChecksState, PullRequest, ReviewState};
use crate::pull_request_state::{PrState, needs_attention, pr_state};

/// The filters of the pull request table. Within one kind any value matches; across kinds all of them must.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrView {
    pub attention_only: bool,
    pub checks: Vec<ChecksState>,
    pub reviews: Vec<ReviewState>,
    pub states: Vec<PrState>,
    pub repos: Vec<String>,
    pub authors: Vec<String>,
}

fn any<T: PartialEq>(values: &[T], value: &T) -> bool {
    values.is_empty() || values.contains(value)
}

impl PrView {
    pub fn is_filtering(&self) -> bool {
        self.attention_only
            || !self.checks.is_empty()
            || !self.reviews.is_empty()
            || !self.states.is_empty()
            || !self.repos.is_empty()
            || !self.authors.is_empty()
    }

    pub fn matches(&self, pr: &PullRequest) -> bool {
        (!self.attention_only || needs_attention(pr))
            && any(&self.checks, &pr.checks)
            && any(&self.reviews, &pr.review)
            && any(&self.states, &pr_state(pr))
            && any(&self.repos, &pr.repo)
            && any(&self.authors, &pr.author)
    }
}

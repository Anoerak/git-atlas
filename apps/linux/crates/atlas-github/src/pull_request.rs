use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksState {
    Success,
    Failure,
    Pending,
    None,
}

impl ChecksState {
    pub const ALL: [Self; 4] = [Self::Success, Self::Failure, Self::Pending, Self::None];

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == key)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Pending => "pending",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewState {
    Approved,
    ChangesRequested,
    Required,
    None,
}

impl ReviewState {
    pub const ALL: [Self; 4] = [Self::Approved, Self::ChangesRequested, Self::Required, Self::None];

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == key)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::ChangesRequested => "changesRequested",
            Self::Required => "required",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeableState {
    Mergeable,
    Conflicting,
    Unknown,
}

impl MergeableState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mergeable => "mergeable",
            Self::Conflicting => "conflicting",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckCounts {
    pub passed: i64,
    pub failed: i64,
    pub pending: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    pub number: i64,
    pub title: String,
    pub url: String,
    pub repo: String,
    pub is_draft: bool,
    pub created_at: String,
    pub updated_at: String,
    pub author: String,
    pub author_is_bot: bool,
    pub branch: String,
    pub is_cross_repository: bool,
    pub labels: Vec<String>,
    pub mergeable: MergeableState,
    pub checks: ChecksState,
    pub check_counts: Option<CheckCounts>,
    pub review: ReviewState,
    pub has_pending_review_requests: bool,
    /// The author's picture address, when GitHub sent one.
    pub author_avatar: Option<String>,
}

impl PullRequest {
    /// The same names and shapes the extension's own pull request has; a value that is absent has no key.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("number".into(), json!(self.number));
        map.insert("url".into(), json!(self.url));
        map.insert("repo".into(), json!(self.repo));
        map.insert("title".into(), json!(self.title));
        map.insert("isDraft".into(), json!(self.is_draft));
        map.insert("createdAt".into(), json!(self.created_at));
        map.insert("updatedAt".into(), json!(self.updated_at));
        map.insert("author".into(), json!(self.author));
        map.insert("authorIsBot".into(), json!(self.author_is_bot));
        map.insert("branch".into(), json!(self.branch));
        map.insert("isCrossRepository".into(), json!(self.is_cross_repository));
        map.insert("labels".into(), json!(self.labels));
        map.insert("mergeable".into(), json!(self.mergeable.as_str()));
        map.insert("checks".into(), json!(self.checks.as_str()));
        if let Some(counts) = self.check_counts {
            map.insert(
                "checkCounts".into(),
                json!({"passed": counts.passed, "failed": counts.failed, "pending": counts.pending}),
            );
        }
        map.insert("review".into(), json!(self.review.as_str()));
        map.insert("hasPendingReviewRequests".into(), json!(self.has_pending_review_requests));
        if let Some(avatar) = &self.author_avatar {
            map.insert("authorAvatar".into(), json!(avatar));
        }
        Value::Object(map)
    }
}

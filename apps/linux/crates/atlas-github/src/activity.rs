//! The live activities, ported from the macOS Kit (`activity.swift`): what is going on right now, with what the bar shows of it and
//! the body of the open card. The builders are in `activity_build`; the feed carries the list (`feed_build`).

use atlas_core::operation::OperationKind;
use atlas_core::rebase_progress::RebaseReason;
use serde_json::{Map, Value, json};

use crate::pull_request::CheckCounts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Operation,
    Push,
    /// A fetch or a pull while it runs.
    Sync,
    Checks,
    Merged,
    ReviewRequested,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Operation => "operation",
            Self::Push => "push",
            Self::Sync => "sync",
            Self::Checks => "checks",
            Self::Merged => "merged",
            Self::ReviewRequested => "reviewRequested",
        }
    }
}

pub const ALL_KINDS: [Kind; 6] =
    [Kind::Operation, Kind::Push, Kind::Sync, Kind::Checks, Kind::Merged, Kind::ReviewRequested];

impl Kind {
    /// The name the settings file uses for it.
    pub fn from_name(name: &str) -> Option<Self> {
        ALL_KINDS.into_iter().find(|kind| kind.as_str() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    Alert,
    Running,
    Info,
    Success,
}

impl Tint {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Alert => "alert",
            Self::Running => "running",
            Self::Info => "info",
            Self::Success => "success",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationBody {
    pub kind: OperationKind,
    pub step: Option<u32>,
    pub total: Option<u32>,
    pub branch: Option<String>,
    pub onto: Option<String>,
    pub stopped_hash: Option<String>,
    pub stopped_subject: Option<String>,
    pub files: Vec<String>,
    pub reason: Option<RebaseReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushBody {
    pub branch: Option<String>,
    pub remote: Option<String>,
    /// Epoch milliseconds, rounded down to 5 s so that a poll does not change the feed.
    pub started_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksBody {
    pub number: i64,
    pub title: String,
    pub repo: String,
    pub url: String,
    pub counts: Option<CheckCounts>,
}

/// A merged or review requested pull request: shown for a few seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullBody {
    pub number: i64,
    pub title: String,
    pub repo: String,
    pub url: String,
    pub author: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    Operation(OperationBody),
    Push(PushBody),
    Checks(ChecksBody),
    Pull(PullBody),
}

/// One thing that is going on. `icon` names a symbol the bar draws; `urgency` orders them (higher first); `lasts` is the seconds a toast
/// stays, none for an activity that lasts as long as its cause, and `until_ms` is when a toast that was made ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub id: String,
    pub kind: Kind,
    pub repo_name: String,
    pub repo_path: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub icon: &'static str,
    pub count: Option<String>,
    pub tint: Tint,
    pub urgency: i32,
    pub lasts: Option<u32>,
    pub until_ms: Option<i64>,
    pub body: Body,
}

/// The urgent activity for the left flank and the next one for the right; at most two are compact.
pub fn compact_pair(activities: &[Activity]) -> (Option<&Activity>, Option<&Activity>) {
    let ordered = ordered(activities);
    (ordered.first().copied(), ordered.get(1).copied())
}

/// Most urgent first, the id breaking a tie, as the macOS Kit sorts them.
pub fn ordered(activities: &[Activity]) -> Vec<&Activity> {
    let mut list: Vec<&Activity> = activities.iter().collect();
    list.sort_by(|left, right| right.urgency.cmp(&left.urgency).then_with(|| left.id.cmp(&right.id)));
    list
}

fn reason_name(reason: RebaseReason) -> &'static str {
    match reason {
        RebaseReason::Conflict => "conflict",
        RebaseReason::Edit => "edit",
        RebaseReason::Failed => "failed",
    }
}

fn put<T: Into<Value>>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(value) = value {
        map.insert(key.into(), value.into());
    }
}

impl Body {
    fn to_json(&self) -> Value {
        let mut map = Map::new();
        match self {
            Self::Operation(body) => {
                map.insert("operation".into(), json!(body.kind.name()));
                map.insert("files".into(), json!(body.files));
                put(&mut map, "step", body.step);
                put(&mut map, "total", body.total);
                put(&mut map, "branch", body.branch.as_deref());
                put(&mut map, "onto", body.onto.as_deref());
                put(&mut map, "stoppedHash", body.stopped_hash.as_deref());
                put(&mut map, "stoppedSubject", body.stopped_subject.as_deref());
                put(&mut map, "reason", body.reason.map(reason_name));
            }
            Self::Push(body) => {
                map.insert("startedAt".into(), json!(body.started_ms));
                put(&mut map, "branch", body.branch.as_deref());
                put(&mut map, "remote", body.remote.as_deref());
            }
            Self::Checks(body) => {
                map.insert("number".into(), json!(body.number));
                map.insert("title".into(), json!(body.title));
                map.insert("repo".into(), json!(body.repo));
                map.insert("url".into(), json!(body.url));
                put(&mut map, "passed", body.counts.map(|c| c.passed));
                put(&mut map, "failed", body.counts.map(|c| c.failed));
                put(&mut map, "pending", body.counts.map(|c| c.pending));
            }
            Self::Pull(body) => {
                map.insert("number".into(), json!(body.number));
                map.insert("title".into(), json!(body.title));
                map.insert("repo".into(), json!(body.repo));
                map.insert("url".into(), json!(body.url));
                put(&mut map, "author", body.author.as_deref());
                put(&mut map, "branch", body.branch.as_deref());
            }
        }
        Value::Object(map)
    }
}

impl Activity {
    /// A toast that ends `lasts` seconds from `now_ms`; any other activity is returned as it is.
    pub fn expiring(mut self, now_ms: i64) -> Self {
        if let Some(seconds) = self.lasts {
            self.until_ms = Some(now_ms + i64::from(seconds) * 1000);
        }
        self
    }

    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), json!(self.id));
        map.insert("kind".into(), json!(self.kind.as_str()));
        map.insert("repo".into(), json!(self.repo_name));
        map.insert("title".into(), json!(self.title));
        map.insert("subtitle".into(), json!(self.subtitle));
        map.insert("icon".into(), json!(self.icon));
        map.insert("tint".into(), json!(self.tint.as_str()));
        map.insert("urgency".into(), json!(self.urgency));
        map.insert("body".into(), self.body.to_json());
        put(&mut map, "repoPath", self.repo_path.as_deref());
        put(&mut map, "count", self.count.as_deref());
        put(&mut map, "until", self.until_ms);
        Value::Object(map)
    }
}

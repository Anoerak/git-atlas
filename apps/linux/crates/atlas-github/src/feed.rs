//! What the shell reads of the app: a small JSON file with what needs the user, the live activities and the state of the open
//! repositories. It is the macOS widget snapshot (version 1, the same key names, sorted) with `running`, `activities` and, for each
//! repository, `files` and `commits` added. No token, no diff and no message body is in it; the file names of the changes and the subjects
//! of the latest commits are, with a cap on each list, and the file is private to the user.

use serde_json::{Map, Value, json};

use crate::activity::Activity;
use crate::pull_request::{CheckCounts, ChecksState, ReviewState};

pub const VERSION: u32 = 1;

/// What is waiting for the user, as the bar shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Needs {
    pub total: usize,
    pub reviews: usize,
    pub failing: usize,
    pub changes_requested: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inbox {
    pub unread: usize,
    pub review_requested: usize,
    pub ci_failures: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pull {
    pub number: i64,
    pub title: String,
    pub repo: String,
    pub url: String,
    pub author: String,
    /// "review" for one someone asked me to review, "mine" for my own.
    pub section: &'static str,
    pub checks: ChecksState,
    pub review: ReviewState,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thread {
    pub id: String,
    pub repo: String,
    pub title: String,
    pub reason: String,
    pub subject_type: String,
    pub unread: bool,
    pub updated_at: String,
    pub url: String,
}

/// One changed file: `group` is "conflicted", "staged", "changed" or "untracked", `status` the letter git gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoFile {
    pub path: String,
    pub group: &'static str,
    pub status: char,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

/// One piece of the lines of a graph row, as the graph of the app draws it: `kind` 0 runs through the row, 1 comes into the dot from
/// the row above, 2 leaves it for the row below; `from` and `to` are columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoLane {
    pub kind: u8,
    pub from: usize,
    pub to: usize,
    pub color: i32,
    pub dashed: bool,
}

/// One commit of the graph, newest first: `column` and `color` are where and in what palette index its dot is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoCommit {
    pub hash: String,
    pub subject: String,
    pub author: String,
    /// Seconds since the epoch.
    pub time: i64,
    pub refs: Vec<String>,
    pub column: usize,
    pub color: i32,
    pub merge: bool,
    pub lanes: Vec<RepoLane>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    pub name: String,
    pub path: String,
    pub branch: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub changes: usize,
    pub staged: usize,
    pub head_hash: Option<String>,
    pub head_subject: Option<String>,
    /// Epoch milliseconds of the last fetch.
    pub fetched_at: Option<i64>,
    /// merge, rebase, cherry-pick or revert, while git is stopped in one.
    pub operation: Option<&'static str>,
    pub step: Option<u32>,
    pub total: Option<u32>,
    pub conflicts: Vec<String>,
    pub files: Vec<RepoFile>,
    pub commits: Vec<RepoCommit>,
    pub failure: Option<String>,
    pub pr_number: Option<i64>,
    pub pr_checks: Option<CheckCounts>,
    pub pr_review: Option<ReviewState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    /// False in the last write of an app that is quitting.
    pub running: bool,
    /// False when the user has turned the widget off in Settings: a widget that reads this hides itself.
    pub widget: bool,
    pub generated_at: String,
    pub signed_in: bool,
    pub login: Option<String>,
    pub needs: Needs,
    pub pulls: Vec<Pull>,
    pub inbox: Inbox,
    pub threads: Vec<Thread>,
    pub activities: Vec<Activity>,
    pub repos: Vec<Repo>,
}

fn put<T: Into<Value>>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(value) = value {
        map.insert(key.into(), value.into());
    }
}

impl Pull {
    fn to_json(&self) -> Value {
        json!({
            "number": self.number, "title": self.title, "repo": self.repo, "url": self.url, "author": self.author,
            "section": self.section, "checks": self.checks.as_str(), "review": self.review.as_str(), "updatedAt": self.updated_at,
        })
    }
}

impl Thread {
    fn to_json(&self) -> Value {
        json!({
            "id": self.id, "repo": self.repo, "title": self.title, "reason": self.reason, "subjectType": self.subject_type,
            "unread": self.unread, "updatedAt": self.updated_at, "url": self.url,
        })
    }
}

impl RepoFile {
    fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("path".into(), json!(self.path));
        map.insert("group".into(), json!(self.group));
        map.insert("status".into(), json!(self.status.to_string()));
        put(&mut map, "additions", self.additions);
        put(&mut map, "deletions", self.deletions);
        Value::Object(map)
    }
}

impl RepoCommit {
    fn to_json(&self) -> Value {
        json!({
            "hash": self.hash, "subject": self.subject, "author": self.author, "time": self.time, "refs": self.refs,
            "column": self.column, "color": self.color, "merge": self.merge,
            "lanes": self.lanes.iter().map(|lane| json!([lane.kind, lane.from, lane.to, lane.color, u8::from(lane.dashed)])).collect::<Vec<_>>(),
        })
    }
}

impl Repo {
    fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".into(), json!(self.name));
        map.insert("path".into(), json!(self.path));
        map.insert("ahead".into(), json!(self.ahead));
        map.insert("behind".into(), json!(self.behind));
        map.insert("changes".into(), json!(self.changes));
        map.insert("staged".into(), json!(self.staged));
        map.insert("conflicts".into(), json!(self.conflicts));
        map.insert("files".into(), Value::Array(self.files.iter().map(RepoFile::to_json).collect()));
        map.insert("commits".into(), Value::Array(self.commits.iter().map(RepoCommit::to_json).collect()));
        put(&mut map, "branch", self.branch.as_deref());
        put(&mut map, "headHash", self.head_hash.as_deref());
        put(&mut map, "headSubject", self.head_subject.as_deref());
        put(&mut map, "fetchedAt", self.fetched_at);
        put(&mut map, "failure", self.failure.as_deref());
        put(&mut map, "operation", self.operation);
        put(&mut map, "step", self.step);
        put(&mut map, "total", self.total);
        put(&mut map, "prNumber", self.pr_number);
        put(
            &mut map,
            "prChecks",
            self.pr_checks.map(|c| json!({ "passed": c.passed, "failed": c.failed, "pending": c.pending })),
        );
        put(&mut map, "prReview", self.pr_review.map(ReviewState::as_str));
        Value::Object(map)
    }
}

impl Feed {
    /// The keys are sorted, as the macOS encoder sorts them; a value that is absent has no key.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("version".into(), json!(VERSION));
        map.insert("running".into(), json!(self.running));
        map.insert("widget".into(), json!(self.widget));
        map.insert("generatedAt".into(), json!(self.generated_at));
        map.insert("signedIn".into(), json!(self.signed_in));
        put(&mut map, "login", self.login.as_deref());
        map.insert(
            "needs".into(),
            json!({
                "total": self.needs.total, "reviews": self.needs.reviews, "failing": self.needs.failing,
                "changesRequested": self.needs.changes_requested,
            }),
        );
        map.insert("pulls".into(), Value::Array(self.pulls.iter().map(Pull::to_json).collect()));
        map.insert(
            "inbox".into(),
            json!({ "unread": self.inbox.unread, "reviewRequested": self.inbox.review_requested, "ciFailures": self.inbox.ci_failures }),
        );
        map.insert("threads".into(), Value::Array(self.threads.iter().map(Thread::to_json).collect()));
        map.insert("activities".into(), Value::Array(self.activities.iter().map(Activity::to_json).collect()));
        map.insert("repos".into(), Value::Array(self.repos.iter().map(Repo::to_json).collect()));
        Value::Object(map)
    }

    pub fn encode(&self) -> String {
        self.to_json().to_string()
    }

    /// Whether `other` says the same, the time it was made aside: a write is worth making only when this is false.
    pub fn same_content(&self, other: &Feed) -> bool {
        Feed { generated_at: other.generated_at.clone(), ..self.clone() } == *other
    }
}

//! Port of the reflog reading of GitAtlasKit (parse-reflog.swift, reflog-models.swift, read-reflog.swift): where HEAD has been, newest
//! first, and which entry of it can be put back. Checked against the extension's own code by tests/reflog_parity.rs.

use crate::git::Git;
use crate::refs::FIELD;
use crate::text::{n_, tl};
use crate::tlf;

pub const REFLOG_FORMAT: &str = "--format=%H%x1f%gd%x1f%gs";
pub const REFLOG_LIMIT: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReflogKind {
    Commit,
    Amend,
    Merge,
    Pull,
    Rebase,
    Reset,
    CherryPick,
    Revert,
    Checkout,
    Other,
}

impl ReflogKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Commit => n_("Commit"),
            Self::Amend => n_("Amend"),
            Self::Merge => n_("Merge"),
            Self::Pull => n_("Pull"),
            Self::Rebase => n_("Rebase"),
            Self::Reset => n_("Reset"),
            Self::CherryPick => n_("Cherry-pick"),
            Self::Revert => n_("Revert"),
            Self::Checkout => n_("Checkout"),
            Self::Other => n_("Other"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Commit => "commit",
            Self::Amend => "amend",
            Self::Merge => "merge",
            Self::Pull => "pull",
            Self::Rebase => "rebase",
            Self::Reset => "reset",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
            Self::Checkout => "checkout",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflogEntry {
    pub hash: String,
    /// Unix seconds.
    pub time: i64,
    /// What git wrote, such as "commit: Fix the bug".
    pub subject: String,
    pub kind: ReflogKind,
    /// The branch HEAD was on after this entry; none while HEAD was detached, as it is during a rebase.
    pub branch: Option<String>,
    /// The checked-out branch can be put back to this entry.
    pub restorable: bool,
}

impl ReflogEntry {
    /// The subject without the words the kind label already says.
    pub fn text(&self) -> String {
        entry_text(self.kind, &self.subject)
    }
}

/// soft keeps the undone changes staged, keep puts the files back too, checkout switches back to where HEAD was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoMode {
    Soft,
    Keep,
    Checkout,
}

impl UndoMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Keep => "keep",
            Self::Checkout => "checkout",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoPlan {
    pub mode: UndoMode,
    pub title: String,
    pub detail: String,
    /// Where HEAD ends up; for a checkout, the commit to detach at when `branch` no longer exists.
    pub hash: String,
    /// The branch a checkout goes back to; none when HEAD was detached.
    pub branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflogData {
    /// The checked-out branch; none when HEAD is detached.
    pub branch: Option<String>,
    pub entries: Vec<ReflogEntry>,
    pub undo: Option<UndoPlan>,
    /// Why there is nothing to undo.
    pub undo_reason: Option<String>,
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// start, pick, continue, finish, abort and the like; none when the entry is not part of a rebase.
pub fn rebase_step(subject: &str) -> Option<&str> {
    let rest = subject.strip_prefix("rebase").or_else(|| subject.strip_prefix("pull"))?;
    let open = rest.find([':', '('])?;
    if rest.as_bytes()[open] != b'(' {
        return None;
    }
    let tail = &rest[open + 1..];
    let length = tail.bytes().take_while(|byte| is_word(*byte)).count();
    (length > 0 && tail.as_bytes().get(length) == Some(&b')')).then(|| &tail[..length])
}

fn one_word(text: &str) -> Option<&str> {
    (!text.is_empty() && !text.chars().any(char::is_whitespace)).then_some(text)
}

/// The two sides of "checkout: moving from A to B"; a side is a full hash when HEAD was detached there.
pub fn checkout_move(subject: &str) -> Option<(&str, &str)> {
    let rest = subject.strip_prefix("checkout: moving from ")?;
    let (from, rest) = rest.split_once(' ')?;
    let to = rest.strip_prefix("to ")?;
    Some((one_word(from)?, one_word(to)?))
}

fn returning_to(subject: &str) -> Option<&str> {
    let at = subject.find("returning to refs/heads/")?;
    let name = &subject[at + "returning to refs/heads/".len()..];
    (!name.is_empty()).then_some(name)
}

pub fn is_full_hash(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn selector_time(selector: &str) -> i64 {
    let Some(at) = selector.rfind("@{") else { return 0 };
    selector[at + 2..]
        .strip_suffix('}')
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0)
}

struct Raw {
    hash: String,
    time: i64,
    subject: String,
}

fn parse_reflog(text: &str) -> Vec<Raw> {
    text.split('\n')
        .filter_map(|line| {
            let parts: Vec<&str> = line.split(FIELD).collect();
            (parts.len() >= 3 && !parts[0].is_empty()).then(|| Raw {
                hash: parts[0].to_string(),
                time: selector_time(parts[1]),
                subject: parts[2].to_string(),
            })
        })
        .collect()
}

pub fn classify(subject: &str) -> ReflogKind {
    if rebase_step(subject).is_some() {
        ReflogKind::Rebase
    } else if subject.starts_with("commit (amend)") {
        ReflogKind::Amend
    } else if subject.starts_with("commit (merge)") || subject.starts_with("merge ") {
        ReflogKind::Merge
    } else if subject.starts_with("commit") {
        ReflogKind::Commit
    } else if subject.starts_with("checkout: moving from") {
        ReflogKind::Checkout
    } else if subject.starts_with("pull") {
        ReflogKind::Pull
    } else if subject.starts_with("reset:") {
        ReflogKind::Reset
    } else if subject.starts_with("cherry-pick") {
        ReflogKind::CherryPick
    } else if subject.starts_with("revert") {
        ReflogKind::Revert
    } else {
        ReflogKind::Other
    }
}

fn branch_of(name: &str) -> Option<String> {
    (!is_full_hash(name)).then(|| name.to_string())
}

// Walks from the newest entry back, following the branch switches, to tell which branch each entry moved.
fn branches_of(raw: &[Raw], current: Option<&str>) -> Vec<Option<String>> {
    let mut branches = Vec::with_capacity(raw.len());
    let mut context = current.map(String::from);
    let mut rebased: Option<String> = None;
    for entry in raw {
        let step = rebase_step(&entry.subject);
        if let Some((from, _)) = checkout_move(&entry.subject) {
            branches.push(context.clone());
            context = branch_of(from);
        } else if matches!(step, Some("finish" | "abort")) {
            rebased = returning_to(&entry.subject).map(String::from).or_else(|| context.clone());
            branches.push(rebased.clone());
            context = None;
        } else if step == Some("start") {
            branches.push(None);
            context = rebased.take();
        } else {
            branches.push(if step.is_some() { None } else { context.clone() });
        }
    }
    branches
}

pub fn read_entries(text: &str, current: Option<&str>) -> Vec<ReflogEntry> {
    let raw = parse_reflog(text);
    let branches = branches_of(&raw, current);
    let head = raw.first().map(|entry| entry.hash.clone());
    raw.into_iter()
        .zip(branches)
        .map(|(entry, branch)| {
            let restorable = current.is_some() && branch.as_deref() == current && Some(&entry.hash) != head.as_ref();
            ReflogEntry {
                kind: classify(&entry.subject),
                hash: entry.hash,
                time: entry.time,
                subject: entry.subject,
                branch,
                restorable,
            }
        })
        .collect()
}

fn short_name(name: &str) -> &str {
    if is_full_hash(name) { &name[..7] } else { name }
}

/// The reflog subject without the words the kind label already says.
pub fn entry_text(kind: ReflogKind, subject: &str) -> String {
    if kind == ReflogKind::Checkout {
        return match checkout_move(subject) {
            Some((from, to)) => format!("{} \u{2192} {}", short_name(from), short_name(to)),
            None => subject.to_string(),
        };
    }
    if kind == ReflogKind::Rebase
        && let Some((step, rest)) = rebase_parts(subject)
    {
        return format!("{step}: {rest}");
    }
    if kind == ReflogKind::Merge && subject.starts_with("merge ") {
        return subject["merge ".len()..].to_string();
    }
    match subject.split_once(':') {
        Some((_, rest)) => rest.strip_prefix(' ').unwrap_or(rest).to_string(),
        None => subject.to_string(),
    }
}

// `^[^(]*\((\w+)\): ?(.*)$`
fn rebase_parts(subject: &str) -> Option<(&str, &str)> {
    let open = subject.find('(')?;
    let tail = &subject[open + 1..];
    let length = tail.bytes().take_while(|byte| is_word(*byte)).count();
    let rest = tail[length..].strip_prefix("):")?;
    (length > 0).then(|| (&tail[..length], rest.strip_prefix(' ').unwrap_or(rest)))
}

fn none(reason: impl Into<String>) -> Result<UndoPlan, String> {
    Err(reason.into())
}

// The title and the detail of an undo that puts the branch back and keeps the files: a sentence of each kind, so that no word is put
// into another. Only a merge, a pull, a reset, a cherry-pick, a revert or a finished rebase comes here.
fn keep_texts(kind: ReflogKind, hash: &str) -> (String, String) {
    let commit = crate::commit::short_hash(hash);
    match kind {
        ReflogKind::Merge => (
            tl("Undo merge"),
            tlf!(
                "The branch goes back to {commit}, where it was before the merge. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
        ReflogKind::Pull => (
            tl("Undo pull"),
            tlf!(
                "The branch goes back to {commit}, where it was before the pull. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
        ReflogKind::Reset => (
            tl("Undo reset"),
            tlf!(
                "The branch goes back to {commit}, where it was before the reset. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
        ReflogKind::CherryPick => (
            tl("Undo cherry-pick"),
            tlf!(
                "The branch goes back to {commit}, where it was before the cherry-pick. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
        ReflogKind::Revert => (
            tl("Undo revert"),
            tlf!(
                "The branch goes back to {commit}, where it was before the revert. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
        _ => (
            tl("Undo rebase"),
            tlf!(
                "The branch goes back to {commit}, where it was before the rebase. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.",
                commit = commit
            ),
        ),
    }
}

fn plan_checkout(entry: &ReflogEntry, before: &ReflogEntry) -> Result<UndoPlan, String> {
    let Some((from, _)) = checkout_move(&entry.subject) else {
        return none(tlf!("Git Atlas cannot undo \"{entry}\".", entry = entry.subject));
    };
    let detached = is_full_hash(from);
    let place = if detached { crate::commit::short_hash(from) } else { from };
    Ok(UndoPlan {
        mode: UndoMode::Checkout,
        title: tl("Undo checkout"),
        detail: tlf!("Switch back to {place}. Your commits do not change.", place = place),
        hash: before.hash.clone(),
        branch: (!detached).then(|| from.to_string()),
    })
}

// The first entry of the rebase that `entries[0]` finished, so the branch can go back to where it was before it.
fn before_rebase(entries: &[ReflogEntry]) -> Option<&ReflogEntry> {
    let start = entries.iter().position(|entry| rebase_step(&entry.subject) == Some("start"))?;
    entries.get(start + 1)
}

/// Works out what undoing the newest reflog entry means, from the reflog alone.
pub fn plan_undo(entries: &[ReflogEntry]) -> Result<UndoPlan, String> {
    let Some(last) = entries.first() else { return none(tl("There is no history yet.")) };
    if entries.len() < 2 {
        return none(tl("This is the first entry of the history, so there is nothing before it."));
    }
    let previous = &entries[1];
    if last.kind == ReflogKind::Checkout {
        return plan_checkout(last, previous);
    }
    if last.kind == ReflogKind::Other {
        return none(tlf!("Git Atlas cannot undo \"{entry}\".", entry = last.subject));
    }
    let mut target = previous;
    if last.kind == ReflogKind::Rebase {
        let step = rebase_step(&last.subject);
        if step != Some("finish") && step != Some("abort") {
            return none(tl("A rebase is in progress. Continue or abort it from the Changes page."));
        }
        let Some(origin) = before_rebase(entries) else {
            return none(tl("The start of that rebase is no longer in the reflog."));
        };
        target = origin;
    }
    if target.hash == last.hash {
        return none(tl("The last action did not move anything."));
    }
    let plan =
        |mode, title: String, detail: String| UndoPlan { mode, title, detail, hash: target.hash.clone(), branch: None };
    match last.kind {
        ReflogKind::Commit => Ok(plan(
            UndoMode::Soft,
            tl("Undo commit"),
            tlf!(
                "The commit \"{subject}\" is removed from the branch. Its changes stay staged, so nothing is lost.",
                subject = entry_text(ReflogKind::Commit, &last.subject)
            ),
        )),
        ReflogKind::Amend => Ok(plan(
            UndoMode::Soft,
            tl("Undo amend"),
            tl(
                "The commit goes back to how it was before the amend. The amended changes stay staged, so nothing is lost.",
            ),
        )),
        kind => {
            let (title, detail) = keep_texts(kind, &target.hash);
            Ok(plan(UndoMode::Keep, title, detail))
        }
    }
}

/// Where HEAD has been, newest first, and what undoing the newest move would do. A repository without commits has no reflog.
pub fn read_reflog(git: &Git) -> ReflogData {
    let limit = format!("--max-count={REFLOG_LIMIT}");
    let text = git.probe(&["reflog", "show", "--date=unix", REFLOG_FORMAT, &limit, "HEAD", "--"]).unwrap_or_default();
    let current = git
        .probe(&["symbolic-ref", "--short", "-q", "HEAD"])
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty());
    let entries = read_entries(text.trim_end_matches('\n'), current.as_deref());
    match plan_undo(&entries) {
        Ok(plan) => ReflogData { branch: current, entries, undo: Some(plan), undo_reason: None },
        Err(reason) => ReflogData { branch: current, entries, undo: None, undo_reason: Some(reason) },
    }
}

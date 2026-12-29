//! What the hover cards show. A commit: its detail and files, and the branches and tags that reach it. A branch: its last commit, where it
//! stands against its upstream and the main branch, a trial merge, the working tree for the current branch and a fortnight of commits.
//! Port of read-cards.swift.

use crate::commit_detail::{CommitView, read_commit};
use crate::git::Git;
use crate::git_error::GitError;
use crate::health_parse::base_name_of;
use crate::health_read::detect_base;
use crate::read_compare::try_merge;
use crate::refs::parse_track;
use crate::remote_actions::list_remotes;
use crate::revision::refused;
use crate::status::read_parsed_status;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContainingRefs {
    pub branches: Vec<String>,
    pub remotes: Vec<String>,
    pub tags: Vec<String>,
}

/// Output of `git for-each-ref --contains <commit> --format=%(refname)`, sorted into branches, remote branches and tags.
pub fn parse_containing(output: &str) -> ContainingRefs {
    let mut found = ContainingRefs::default();
    for line in output.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("refs/heads/") {
            found.branches.push(name.to_string());
        } else if let Some(name) = line.strip_prefix("refs/remotes/").filter(|_| !line.ends_with("/HEAD")) {
            found.remotes.push(name.to_string());
        } else if let Some(name) = line.strip_prefix("refs/tags/") {
            found.tags.push(name.to_string());
        }
    }
    found
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitCard {
    pub view: CommitView,
    pub refs: ContainingRefs,
}

pub fn read_commit_card(git: &Git, hash: &str) -> Result<CommitCard, GitError> {
    let (view, refs) = std::thread::scope(|scope| {
        let refs = scope.spawn(|| {
            git.probe(&[
                "for-each-ref",
                "--contains",
                hash,
                "--format=%(refname)",
                "refs/heads",
                "refs/remotes",
                "refs/tags",
            ])
        });
        let view = read_commit(git, hash);
        (view, refs.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    });
    Ok(CommitCard { view: view?, refs: parse_containing(&refs.unwrap_or_default()) })
}

pub const ACTIVITY_DAYS: i64 = 14;
const ACTIVITY_STEP_DAYS: i64 = 2;
const STARTED_SCAN: usize = 500;

/// Commits per two-day step over the last 14 days, oldest first.
pub fn bucket_activity(times: &[i64], now: i64) -> Vec<usize> {
    let steps = (ACTIVITY_DAYS as f64 / ACTIVITY_STEP_DAYS as f64).ceil() as usize;
    let mut counts = vec![0; steps];
    for time in times {
        let age = (now - time).div_euclid(86_400 * ACTIVITY_STEP_DAYS);
        if age >= 0 && (age as usize) < steps {
            counts[steps - 1 - age as usize] += 1;
        }
    }
    counts
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchTrack {
    pub name: String,
    pub ahead: u32,
    pub behind: u32,
    /// The remote branch the local one followed is gone.
    pub gone: bool,
}

/// The numbers of `%(upstream:track)` and whether the remote branch the local one followed is gone.
pub fn parse_track_state(text: &str) -> (u32, u32, bool) {
    let (ahead, behind) = parse_track(text);
    let gone = text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "gone");
    (ahead, behind, gone)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalState {
    pub staged: usize,
    pub changed: usize,
    pub untracked: usize,
    pub stashes: usize,
}

/// What a trial merge of the branch into the main branch says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeCheck {
    Itself,
    Unknown,
    Merged,
    Clean,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchCard {
    pub name: String,
    pub is_remote: bool,
    pub current: bool,
    pub hash: String,
    pub subject: String,
    pub author: String,
    pub time: i64,
    pub upstream: Option<BranchTrack>,
    pub local: Option<LocalState>,
    pub activity: Vec<usize>,
    pub activity_total: usize,
    pub base: Option<String>,
    pub base_ahead: Option<usize>,
    pub base_behind: Option<usize>,
    /// When its oldest commit that the base lacks was made.
    pub started_time: Option<i64>,
    pub merge: MergeCheck,
    pub conflicts: Vec<String>,
}

fn merge_check(
    git: &Git,
    base: Option<&str>,
    remotes: &[String],
    name: &str,
    hash: &str,
    ahead: Option<usize>,
) -> (MergeCheck, Vec<String>) {
    let Some(base) = base else { return (MergeCheck::Unknown, vec![]) };
    if name == base || base_name_of(Some(base), remotes).is_some_and(|short| short == name) {
        return (MergeCheck::Itself, vec![]);
    }
    if ahead == Some(0) {
        return (MergeCheck::Merged, vec![]);
    }
    let trial = try_merge(git, base, hash);
    if !trial.supported || trial.error.is_some() {
        return (MergeCheck::Unknown, vec![]);
    }
    if trial.conflicts.is_empty() { (MergeCheck::Clean, vec![]) } else { (MergeCheck::Conflict, trial.conflicts) }
}

/// (behind, ahead) of `hash` against `base`, as `base...hash` counts them.
fn against(git: &Git, base: &str, hash: &str) -> Option<(usize, usize)> {
    let text = git.probe(&["rev-list", "--left-right", "--count", &format!("{base}...{hash}"), "--"])?;
    let pair: Vec<usize> = text.split_whitespace().filter_map(|part| part.parse().ok()).collect();
    (pair.len() == 2).then(|| (pair[0], pair[1]))
}

fn local_state(git: &Git) -> Option<LocalState> {
    let status = read_parsed_status(git).ok()?;
    let stashes = git.probe(&["stash", "list"]).map_or(0, |text| text.lines().filter(|line| !line.is_empty()).count());
    Some(LocalState {
        staged: status.staged.len(),
        changed: status.changed.len() + status.conflicted.len(),
        untracked: status.untracked.len(),
        stashes,
    })
}

fn times_of(text: Option<String>) -> Vec<i64> {
    text.unwrap_or_default().lines().filter_map(|line| line.trim().parse().ok()).collect()
}

fn joined<T>(handle: std::thread::ScopedJoinHandle<'_, T>) -> T {
    handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// `name` is as the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
pub fn read_branch_card(git: &Git, name: &str, now: i64) -> Result<BranchCard, GitError> {
    let plain =
        !name.is_empty() && !name.starts_with('-') && !name.chars().any(|c| c.is_control() || c.is_whitespace());
    if !plain {
        return Err(refused("for-each-ref", name));
    }
    let is_local = git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")]).is_some();
    let full = format!("{}{name}", if is_local { "refs/heads/" } else { "refs/remotes/" });
    let fields = [
        "%(refname)",
        "%(objectname)",
        "%(upstream:short)",
        "%(upstream:track)",
        "%(committerdate:unix)",
        "%(authorname)",
        "%(subject)",
        "%(HEAD)",
    ]
    .join("%1f");
    let text = git.run(&["for-each-ref", &format!("--format={fields}"), &full])?;
    // The pattern also matches the branches below a name that is a folder too, so the line is picked by its name.
    let parts: Vec<&str> = text
        .lines()
        .map(|line| line.split('\u{1f}').collect::<Vec<_>>())
        .find(|parts| parts.len() >= 8 && parts[0] == full)
        .ok_or_else(|| refused("for-each-ref", name))?;
    let (hash, upstream_name, track, time, author, subject) = (
        parts[1].to_string(),
        parts[2],
        parts[3],
        parts[4].parse().unwrap_or(0),
        parts[5].to_string(),
        parts[6].to_string(),
    );
    let current = parts[7] == "*";
    let remotes = list_remotes(git);
    let base = detect_base(git, None, &remotes);
    let counts = base.as_deref().filter(|base| *base != name).and_then(|base| against(git, base, &hash));
    let behind_main = counts.map(|(_, ahead)| ahead);
    // The branch's own commits; the main branch itself counts everything it has.
    let range = base
        .as_deref()
        .filter(|base| counts.is_some() && *base != name)
        .map_or_else(|| hash.clone(), |base| format!("{base}..{hash}"));
    let since = format!("--since={}", now - ACTIVITY_DAYS * 86_400);
    let (recent, local, started, check) = std::thread::scope(|scope| {
        let recent = scope.spawn(|| git.probe(&["log", "--format=%at", &since, "--max-count=2000", &range, "--"]));
        let local = scope.spawn(|| current.then(|| local_state(git)).flatten());
        let started = scope.spawn(|| match (&base, behind_main) {
            (Some(base), Some(ahead)) if ahead > 0 => git.probe(&[
                "log",
                "--format=%at",
                &format!("--max-count={STARTED_SCAN}"),
                &format!("{base}..{hash}"),
                "--",
            ]),
            _ => None,
        });
        let check = merge_check(git, base.as_deref(), &remotes, name, &hash, behind_main);
        (joined(recent), joined(local), joined(started), check)
    });
    let activity = bucket_activity(&times_of(recent), now);
    let upstream = (!upstream_name.is_empty()).then(|| {
        let (ahead, behind, gone) = parse_track_state(track);
        BranchTrack { name: upstream_name.to_string(), ahead, behind, gone }
    });
    Ok(BranchCard {
        name: name.to_string(),
        is_remote: !is_local,
        current,
        hash,
        subject,
        author,
        time,
        upstream,
        local,
        activity_total: activity.iter().sum(),
        activity,
        base,
        base_ahead: counts.map(|(_, ahead)| ahead),
        base_behind: counts.map(|(behind, _)| behind),
        started_time: times_of(started).last().copied(),
        merge: check.0,
        conflicts: check.1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs_that_contain_a_commit_are_sorted_into_branches_remotes_and_tags() {
        let found = parse_containing(
            "refs/heads/main\nrefs/heads/feature/x\nrefs/remotes/origin/main\nrefs/remotes/origin/HEAD\nrefs/tags/v1\nrefs/stash\n\n",
        );
        assert_eq!(
            found,
            ContainingRefs {
                branches: vec!["main".into(), "feature/x".into()],
                remotes: vec!["origin/main".into()],
                tags: vec!["v1".into()]
            }
        );
        assert_eq!(parse_containing(""), ContainingRefs::default());
    }

    #[test]
    fn a_fortnight_of_commits_is_counted_per_two_days_oldest_first() {
        let day = 86_400;
        let now = 100 * day;
        let counts = bucket_activity(
            &[now, now - 1, now - 2 * day, now - 3 * day, now - 13 * day, now - 14 * day, now - 30 * day, now + 5],
            now,
        );
        // The two newest are in the last step, the next two in the step before it, the oldest one in the first step; the rest are outside.
        assert_eq!(counts, vec![1, 0, 0, 0, 0, 2, 2]);
    }

    #[test]
    fn the_track_of_a_branch_gives_its_counts_and_whether_the_remote_one_is_gone() {
        assert_eq!(parse_track_state("[ahead 2, behind 1]"), (2, 1, false));
        assert_eq!(parse_track_state("[gone]"), (0, 0, true));
        assert_eq!(parse_track_state(""), (0, 0, false));
        assert_eq!(parse_track_state("[ahead 3]"), (3, 0, false));
    }
}

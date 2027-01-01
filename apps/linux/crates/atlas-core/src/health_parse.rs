//! Port of parse-health.swift and protect.swift: the for-each-ref format of the list, how a line becomes a branch, and which branches are
//! never offered for deletion.

use std::collections::{HashMap, HashSet};

use crate::health_model::{HealthBranch, HealthKind, STALE_DAYS};
use crate::refs::{FIELD, split_remote};
use crate::text::n_;

const HEADS: &str = "refs/heads/";
const REMOTES: &str = "refs/remotes/";
const DAY: i64 = 86_400;

pub const HEALTH_FORMAT: &str = "%(refname)%1f%(objectname)%1f%(upstream)%1f%(upstream:track)%1f%(worktreepath)%1f%(committerdate:unix)%1f%(authorname)%1f%(HEAD)";

pub fn counts_format(base: &str) -> String {
    format!("%(refname)%1f%(ahead-behind:{base})")
}

/// Output of for-each-ref with `%(ahead-behind:<base>)`: "<refname> <ahead> <behind>" per line, fields split by the unit separator.
pub fn parse_counts(output: &str) -> HashMap<String, (u32, u32)> {
    let mut counts = HashMap::new();
    for line in output.split('\n') {
        let fields: Vec<&str> = line.split(FIELD).collect();
        if fields.len() < 2 || fields[0].is_empty() {
            continue;
        }
        let pair: Vec<u32> = fields[1].split(' ').filter_map(|number| number.parse().ok()).collect();
        if pair.len() == 2 {
            counts.insert(fields[0].to_string(), (pair[0], pair[1]));
        }
    }
    counts
}

pub struct HealthInput<'a> {
    pub remote_names: &'a [String],
    /// Full names of the refs whose commits are all in the base.
    pub merged: &'a HashSet<String>,
    /// None when git is too old to count (before 2.41).
    pub counts: Option<&'a HashMap<String, (u32, u32)>>,
    /// The local name of the main branch, such as "main".
    pub base_name: Option<&'a str>,
    pub now: i64,
}

const MAIN_NAMES: [&str; 10] =
    ["main", "master", "develop", "development", "dev", "trunk", "stable", "production", "prod", "staging"];

/// Whether a branch name is the main branch of the repository: the base itself or a name that stands for one.
pub fn is_main_name(name: &str, base_name: Option<&str>) -> bool {
    Some(name) == base_name || MAIN_NAMES.contains(&name)
}

/// Branches that Git Atlas will not delete from the health list. `name` is the branch name without its remote.
// Why a branch cannot be deleted from here, as its row says it; the window translates each where it shows it.
pub(crate) const CHECKED_OUT_HERE: &str = n_("Checked out here");
pub(crate) const CHECKED_OUT_ELSEWHERE: &str = n_("Checked out in another worktree");
pub(crate) const MAIN_BRANCH: &str = n_("Main branch");
pub(crate) const RELEASE_BRANCH: &str = n_("Release branch");

pub fn protected_reason(
    name: &str,
    current: bool,
    other_worktree: bool,
    base_name: Option<&str>,
) -> Option<&'static str> {
    if current {
        Some(CHECKED_OUT_HERE)
    } else if other_worktree {
        Some(CHECKED_OUT_ELSEWHERE)
    } else if is_main_name(name, base_name) {
        Some(MAIN_BRANCH)
    } else if name.starts_with("release/") {
        Some(RELEASE_BRANCH)
    } else {
        None
    }
}

/// The local name of the main branch: "main" for origin/main, and a local branch name as it is.
pub fn base_name_of(base: Option<&str>, remote_names: &[String]) -> Option<String> {
    let base = base?;
    Some(split_remote(base, remote_names).map_or_else(|| base.to_string(), |(_, branch)| branch))
}

// `\bgone\b` in the tracking text.
fn says_gone(track: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    track.match_indices("gone").any(|(at, word)| {
        let before = track[..at].chars().next_back();
        let after = track[at + word.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

pub fn parse_health(output: &str, input: &HealthInput) -> Vec<HealthBranch> {
    let mut branches = Vec::new();
    for line in output.split('\n') {
        let f: Vec<&str> = line.split(FIELD).collect();
        if f.len() < 8 || f[0].is_empty() || f[1].is_empty() {
            continue;
        }
        let (full_name, hash, upstream, track, worktree, author, head) = (f[0], f[1], f[2], f[3], f[4], f[6], f[7]);
        let local = full_name.starts_with(HEADS);
        let (remote, short) = if local {
            (None, full_name[HEADS.len()..].to_string())
        } else {
            let Some(rest) = full_name.strip_prefix(REMOTES) else { continue };
            match split_remote(rest, input.remote_names) {
                Some((remote, branch)) if branch != "HEAD" => (Some(remote), branch),
                _ => continue,
            }
        };
        let current = head == "*";
        let merged = input.merged.contains(full_name);
        let gone = local && says_gone(track);
        let counts = input.counts.and_then(|counts| counts.get(full_name));
        let seconds: i64 = f[5].parse().unwrap_or(0);
        branches.push(HealthBranch {
            full_name: full_name.to_string(),
            name: if local { short.clone() } else { full_name[REMOTES.len()..].to_string() },
            kind: if local { HealthKind::Branch } else { HealthKind::Remote },
            remote,
            hash: hash.to_string(),
            time: seconds,
            author: author.to_string(),
            ahead: counts.map(|pair| pair.0),
            behind: counts.map(|pair| pair.1),
            upstream: (!upstream.is_empty()).then(|| upstream.strip_prefix(REMOTES).unwrap_or(upstream).to_string()),
            merged,
            gone,
            stale: seconds > 0 && input.now - seconds > STALE_DAYS * DAY,
            local_only: local && !merged && (upstream.is_empty() || gone),
            protected_reason: protected_reason(
                &short,
                current,
                local && !current && !worktree.is_empty(),
                input.base_name,
            ),
        });
    }
    branches
}

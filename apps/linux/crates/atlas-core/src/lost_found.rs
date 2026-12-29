//! Lost and Found: commits that no branch, tag, remote branch, stash or HEAD reaches any more, after a hard reset, a deleted branch, an
//! amend or a rebase. The reflogs still remember most of them for a while; a scan of every object finds the rest. Nothing here
//! changes the checkout or a branch: a commit is kept by giving it a new branch.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};

/// Commits read in one search, and tips shown. A repository with more lost than this shows the newest.
const COMMITS: usize = 2000;
const TIPS: usize = 200;
const FILES: usize = 200;
const FORMAT: &str = "--format=%H%x1f%P%x1f%at%x1f%an%x1f%s";
// A scan of every object of a big repository can take minutes.
const DEEP_TIME: Duration = Duration::from_secs(900);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostCommit {
    pub hash: String,
    pub parents: Vec<String>,
    pub time: i64,
    pub author: String,
    pub subject: String,
}

/// The newest commit of a lost line of history: what a branch was pointing at, or would be made to point at to keep the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostTip {
    pub commit: LostCommit,
    /// Commits of the line that are lost, this one included.
    pub commits: usize,
}

pub fn parse(text: &str) -> Vec<LostCommit> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split('\u{1f}');
            let hash = fields.next()?.trim();
            if hash.len() < 7 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            let parents = fields.next()?.split_whitespace().map(str::to_string).collect();
            let time = fields.next()?.trim().parse().ok()?;
            let author = fields.next()?.to_string();
            let subject = fields.next().unwrap_or("").to_string();
            Some(LostCommit { hash: hash.to_string(), parents, time, author, subject })
        })
        .collect()
}

/// The lines of history in a set of lost commits: a tip is one that no other commit of the set has as a parent, and its count is
/// every commit of the set it reaches. Newest first.
pub fn tips(commits: Vec<LostCommit>) -> Vec<LostTip> {
    let by_hash: HashMap<&str, &LostCommit> = commits.iter().map(|commit| (commit.hash.as_str(), commit)).collect();
    let parents: HashSet<&str> = commits
        .iter()
        .flat_map(|commit| commit.parents.iter().map(String::as_str))
        .filter(|parent| by_hash.contains_key(parent))
        .collect();
    let mut found: Vec<LostTip> = commits
        .iter()
        .filter(|commit| !parents.contains(commit.hash.as_str()))
        .map(|tip| {
            let mut seen: HashSet<&str> = HashSet::new();
            let mut stack = vec![tip.hash.as_str()];
            while let Some(hash) = stack.pop() {
                if !seen.insert(hash) {
                    continue;
                }
                if let Some(commit) = by_hash.get(hash) {
                    stack.extend(
                        commit.parents.iter().map(String::as_str).filter(|parent| by_hash.contains_key(parent)),
                    );
                }
            }
            LostTip { commit: tip.clone(), commits: seen.len() }
        })
        .collect();
    found.sort_by(|a, b| b.commit.time.cmp(&a.commit.time).then_with(|| a.commit.hash.cmp(&b.commit.hash)));
    found.truncate(TIPS);
    found
}

/// What the reflogs remember: commits some reflog reaches and nothing live does.
pub fn find(git: &Git) -> Result<Vec<LostTip>, ActionError> {
    let max = format!("--max-count={COMMITS}");
    let mut args = vec!["log", FORMAT, max.as_str(), "--reflog", "--not", "--branches", "--tags", "--remotes"];
    // A stash is alive while it is on the list, and only the newest is a ref: each of them is named so that none counts as lost.
    let stashes: Vec<String> = git
        .probe(&["reflog", "show", "--format=%H", "refs/stash", "--"])
        .map(|text| text.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    args.extend(stashes.iter().map(String::as_str));
    // A repository with no commit yet has no HEAD to name.
    if git.probe(&["rev-parse", "--verify", "-q", "HEAD"]).is_some() {
        args.push("HEAD");
    }
    args.push("--");
    Ok(tips(parse(&git.run(&args)?)))
}

/// Every unreachable commit of the object database, which also finds the ones the reflogs forgot, such as the commits of a branch
/// that was deleted. It reads every object, so it is slower, and it stops when the run is cancelled.
pub fn find_deep(git: &Git) -> Result<Vec<LostTip>, ActionError> {
    let options = RunOptions { timeout: Some(DEEP_TIME), ..RunOptions::default() };
    let listed = git.run_with(&["fsck", "--unreachable", "--no-reflogs", "--no-progress"], options)?;
    let hashes: Vec<&str> = listed
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            matches!(words.next(), Some("unreachable" | "dangling")).then_some(())?;
            (words.next() == Some("commit")).then_some(())?;
            words.next()
        })
        .take(COMMITS)
        .collect();
    let mut commits = Vec::new();
    for chunk in hashes.chunks(200) {
        let mut args = vec!["log", "--no-walk=unsorted", FORMAT];
        args.extend(chunk);
        args.push("--");
        commits.extend(parse(&git.run(&args)?));
    }
    Ok(tips(commits))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    pub message: String,
    /// Status letter and path, against the first parent. Empty for a merge.
    pub files: Vec<(char, String)>,
    /// Files past the first few hundred.
    pub more: usize,
    pub merge: bool,
}

pub fn detail(git: &Git, hash: &str) -> Result<Detail, ActionError> {
    let message = git.run(&["show", "--no-patch", "--format=%B", hash, "--"])?.trim().to_string();
    let parents = git.run(&["show", "--no-patch", "--format=%P", hash, "--"])?;
    let merge = parents.split_whitespace().count() > 1;
    let mut files = Vec::new();
    if !merge {
        let listed = git.run(&[
            "-c",
            "core.quotepath=false",
            "diff-tree",
            "--root",
            "--no-commit-id",
            "--name-status",
            "-r",
            hash,
            "--",
        ])?;
        for line in listed.lines() {
            let Some((status, path)) = line.split_once('\t') else { continue };
            files.push((status.chars().next().unwrap_or('M'), path.to_string()));
        }
    }
    let more = files.len().saturating_sub(FILES);
    files.truncate(FILES);
    Ok(Detail { message, files, more, merge })
}

/// A name for the branch that keeps a commit: `recovered/` and the words of its subject, with a number when that is taken.
pub fn branch_name(subject: &str, hash: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut slug = String::new();
    for ch in subject.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug: String = slug.trim_matches('-').chars().take(40).collect();
    let slug = slug.trim_end_matches('-');
    let base = if slug.is_empty() {
        format!("recovered/{}", crate::commit::short_hash(hash))
    } else {
        format!("recovered/{slug}")
    };
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|name| !taken(name)).unwrap_or(base)
}

/// Gives the commit a branch and nothing else: the checkout and the other branches stay as they are. Returns the name.
pub fn keep(git: &Git, hash: &str, subject: &str) -> Result<String, ActionError> {
    let exists = |name: &str| git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")]).is_some();
    let name = branch_name(subject, hash, exists);
    git.run(&["branch", "--no-track", &name, hash])?;
    Ok(name)
}

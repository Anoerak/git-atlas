//! What the editor needs to start: the commits of the branch above the base, newest first. Port of rebase-source.swift.

use std::collections::{HashMap, HashSet};

use crate::action_error::ActionError;
use crate::action_support::require_branch;
use crate::avatar_key::avatar_key;
use crate::git::Git;
use crate::operation::{OperationKind, read_operation};
use crate::rebase_model::{MAX_REBASE_COMMITS, RebaseCommit, RebaseKind, RebaseOptions};
use crate::status::read_parsed_status;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseSource {
    pub branch: String,
    pub head_hash: String,
    /// What the user chose to rebase onto, as typed (a branch name or a hash).
    pub label: String,
    pub base: RebaseCommit,
    pub commits: Vec<RebaseCommit>,
    pub upstream: Option<String>,
    /// Tracked changes that autostash would put away, and files it leaves where they are.
    pub stashable: usize,
    pub untracked: usize,
    pub autosquash: bool,
    pub options: RebaseOptions,
    pub backup_name: String,
}

const FIELD: char = '\u{1f}';
const RECORD: char = '\u{1e}';
const FORMAT: &str = "%m%x1f%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%s%x1f%b%x1e";

struct Row {
    mark: String,
    parents: usize,
    commit: RebaseCommit,
}

fn parse_rows(output: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for part in output.split(RECORD) {
        let text = part.strip_prefix('\n').unwrap_or(part);
        let fields: Vec<&str> = text.split(FIELD).collect();
        if fields.len() < 7 || fields[1].is_empty() {
            continue;
        }
        let body = fields[7..].join(&FIELD.to_string()).trim().to_string();
        let commit = RebaseCommit {
            hash: fields[1].to_string(),
            subject: fields[6].to_string(),
            body,
            author_name: fields[3].to_string(),
            author_email: fields[4].to_string(),
            author_time: fields[5].parse().unwrap_or(0),
            avatar: avatar_key(fields[4]),
            kind: RebaseKind::Pick,
            pushed: false,
            files: 0,
            additions: 0,
            deletions: 0,
        };
        let parents = if fields[2].is_empty() { 0 } else { fields[2].split(' ').count() };
        rows.push(Row { mark: fields[0].to_string(), parents, commit });
    }
    rows
}

/// `git log --numstat` with a marker line per commit: the files, additions and deletions of each.
fn parse_stats(output: &str) -> HashMap<String, (u32, u32, u32)> {
    let mut stats = HashMap::new();
    for block in output.split(RECORD) {
        let mut lines = block.lines().filter(|line| !line.is_empty());
        let Some(hash) = lines.next() else { continue };
        let mut stat = (0, 0, 0);
        for line in lines {
            let mut parts = line.split('\t');
            stat.0 += 1;
            stat.1 += parts.next().and_then(|number| number.parse().ok()).unwrap_or(0);
            stat.2 += parts.next().and_then(|number| number.parse().ok()).unwrap_or(0);
        }
        stats.insert(hash.to_string(), stat);
    }
    stats
}

fn kind_of(row: &Row) -> RebaseKind {
    if row.parents > 1 {
        RebaseKind::Merge
    } else if row.mark == "=" {
        RebaseKind::Upstream
    } else {
        RebaseKind::Pick
    }
}

/// `<branch>-before-rebase`, or the same with a number when that name is taken.
pub fn free_backup_name(git: &Git, branch: &str) -> String {
    (1..)
        .map(
            |attempt| {
                if attempt == 1 {
                    format!("{branch}-before-rebase")
                } else {
                    format!("{branch}-before-rebase-{attempt}")
                }
            },
        )
        .find(|name| git.probe(&["rev-parse", "--verify", "--quiet", &format!("refs/heads/{name}")]).is_none())
        .unwrap_or_default()
}

fn trimmed(text: Option<String>) -> String {
    text.map(|text| text.trim().to_string()).unwrap_or_default()
}

/// Reads the commits above `onto`. A reason the editor cannot open for this base comes back as a refusal.
pub fn read_rebase_source(git: &Git, onto: &str, defaults: RebaseOptions) -> Result<RebaseSource, ActionError> {
    // A stopped rebase leaves HEAD detached, so the operation has to be named before the missing branch is.
    if let Some(operation) = read_operation(git) {
        return Err(ActionError::refused(tl(match operation {
            OperationKind::Merge => n_("A merge is in progress. Finish or abort it before starting a rebase."),
            OperationKind::Rebase => n_("A rebase is in progress. Finish or abort it before starting a rebase."),
            OperationKind::CherryPick => {
                n_("A cherry-pick is in progress. Finish or abort it before starting a rebase.")
            }
            OperationKind::Revert => n_("A revert is in progress. Finish or abort it before starting a rebase."),
        })));
    }
    let branch = require_branch(git, n_("Check out a branch before rebasing it."))?;
    let head_hash = trimmed(git.probe(&["rev-parse", "--verify", "-q", "HEAD"]));
    let not_a_commit = || ActionError::refused(tlf!("{onto} is not a commit of this repository.", onto = onto));
    if onto.is_empty() || onto.starts_with('-') {
        return Err(not_a_commit());
    }
    let onto_hash = trimmed(git.probe(&["rev-parse", "--verify", "--quiet", &format!("{onto}^{{commit}}")]));
    if onto_hash.is_empty() {
        return Err(not_a_commit());
    }
    if onto_hash == head_hash {
        return Err(ActionError::refused(tlf!(
            "{branch} is already at {onto}, so there is nothing to rebase.",
            branch = branch,
            onto = onto
        )));
    }

    let range = format!("{onto_hash}...{head_hash}");
    let count: usize = trimmed(git.probe(&["rev-list", "--count", "--right-only", &range])).parse().unwrap_or(0);
    if count > MAX_REBASE_COMMITS {
        return Err(ActionError::refused(tlnf!(
            "{count} commit sits above {onto}. Choose a base closer to the branch: the editor handles up to {limit}.",
            "{count} commits sit above {onto}. Choose a base closer to the branch: the editor handles up to {limit}.",
            count,
            onto = onto,
            limit = MAX_REBASE_COMMITS
        )));
    }

    let upstream = Some(trimmed(git.probe(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])))
        .filter(|name| !name.is_empty());
    let format_arg = format!("--format={FORMAT}");
    let stat_format = format!("--format={RECORD}%H");
    let flags = ["--topo-order", "--cherry-mark", "--right-only"];
    let log = git.run(&[&["log"][..], &flags, &[range.as_str(), &format_arg, "--"]].concat())?;
    let rows = parse_rows(&log);
    if !rows.iter().any(|row| kind_of(row) == RebaseKind::Pick) {
        return Err(ActionError::refused(tlf!(
            "{branch} has no commit that {onto} lacks, so there is nothing to rebase.",
            branch = branch,
            onto = onto
        )));
    }
    let numstat =
        git.run(&[&["log"][..], &flags, &[range.as_str(), "--no-merges", "--numstat", &stat_format, "--"]].concat())?;
    let stats = parse_stats(&numstat);
    let pushed: HashSet<String> = upstream
        .as_ref()
        .and_then(|upstream| git.probe(&["rev-list", upstream, &format!("^{onto_hash}")]))
        .map(|text| text.lines().filter(|line| !line.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();

    let build = |row: &Row, kind: RebaseKind, was_pushed: bool| {
        let mut commit = row.commit.clone();
        let (files, additions, deletions) = stats.get(&commit.hash).copied().unwrap_or_default();
        commit.kind = kind;
        commit.pushed = was_pushed;
        commit.files = files;
        commit.additions = additions;
        commit.deletions = deletions;
        commit
    };
    let base_log = git.run(&["log", "-1", &format_arg, &onto_hash, "--"])?;
    let base_row = parse_rows(&base_log).into_iter().next().ok_or_else(not_a_commit)?;
    let status = read_parsed_status(git)?;
    let autosquash = trimmed(git.probe(&["config", "--type=bool", "--get", "rebase.autoSquash"])) == "true";
    Ok(RebaseSource {
        backup_name: free_backup_name(git, &branch),
        branch,
        head_hash,
        label: onto.to_string(),
        base: build(&base_row, RebaseKind::Pick, false),
        commits: rows.iter().map(|row| build(row, kind_of(row), pushed.contains(&row.commit.hash))).collect(),
        upstream,
        stashable: status.staged.len() + status.changed.len(),
        untracked: status.untracked.len(),
        autosquash,
        options: defaults,
    })
}

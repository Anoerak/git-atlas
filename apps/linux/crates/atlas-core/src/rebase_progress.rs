// Port of read-rebase-progress.swift.

use std::fs;
use std::path::Path;

use crate::commit::short_hash;
use crate::git::Git;
use crate::operation::absolute_git_dir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebaseReason {
    Conflict,
    Edit,
    Failed,
}

/// How far a rebase that stopped has come, read from git's own state files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseProgress {
    pub step: u32,
    pub total: u32,
    pub branch: Option<String>,
    pub onto: String,
    pub stopped_hash: Option<String>,
    pub stopped_subject: String,
    pub reason: RebaseReason,
    /// The uncommitted changes are put away and come back when the rebase ends.
    pub autostash: bool,
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).map(|text| text.trim().to_string()).unwrap_or_default()
}

fn onto_label(git: &Git, hash: &str) -> String {
    let names =
        git.probe(&["for-each-ref", "--points-at", hash, "--format=%(refname:short)", "refs/heads", "refs/remotes"]);
    names
        .and_then(|text| text.lines().find(|line| !line.is_empty()).map(String::from))
        .unwrap_or_else(|| short_hash(hash).to_string())
}

/// Where a rebase that stopped stands, from the files git keeps in the repository while it runs.
pub fn read_rebase_progress(git: &Git, conflicted: usize) -> Option<RebaseProgress> {
    let git_dir = absolute_git_dir(git)?;
    let (merge, apply) = (git_dir.join("rebase-merge"), git_dir.join("rebase-apply"));
    let is_merge = merge.exists();
    if !is_merge && !apply.exists() {
        return None;
    }
    let dir = if is_merge { merge } else { apply };
    let file = |name: &str| read(&dir.join(name));
    let (step, total) = (file(if is_merge { "msgnum" } else { "next" }), file(if is_merge { "end" } else { "last" }));
    let (head, onto) = (file("head-name"), file("onto"));
    let (stopped, done) = if is_merge { (file("stopped-sha"), file("done")) } else { (String::new(), String::new()) };
    let last_command = done.rsplit('\n').next().unwrap_or("").trim().split(' ').next().unwrap_or("");
    let subject = if stopped.is_empty() {
        String::new()
    } else {
        git.probe(&["log", "-1", "--format=%s", &stopped, "--"]).map(|text| text.trim().to_string()).unwrap_or_default()
    };
    let branch = head.strip_prefix("refs/heads/").unwrap_or(&head).to_string();
    Some(RebaseProgress {
        step: step.parse().unwrap_or(0),
        total: total.parse().unwrap_or(0),
        branch: (!branch.is_empty()).then_some(branch),
        onto: if onto.is_empty() { String::new() } else { onto_label(git, &onto) },
        stopped_hash: (!stopped.is_empty()).then_some(stopped),
        stopped_subject: subject,
        reason: if conflicted > 0 {
            RebaseReason::Conflict
        } else if last_command == "edit" || last_command == "e" {
            RebaseReason::Edit
        } else {
            RebaseReason::Failed
        },
        autostash: dir.join("autostash").exists(),
    })
}

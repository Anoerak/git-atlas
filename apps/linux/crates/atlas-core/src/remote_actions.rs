//! Port of fetch-actions.swift and remote-actions.swift: fetch, pull and push, and the questions they leave to the caller (how to
//! combine two histories, which remote to publish to, whether to force a branch that was rewritten here). Every run of git here is
//! started with GIT_TERMINAL_PROMPT=0 by `Git`, so a remote that needs a password fails instead of waiting for one.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullOutcome {
    Done,
    /// Both sides have new commits and `pull.rebase` is not set: the caller asks how to combine them, then calls `combine_with_upstream`.
    Diverged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushOutcome {
    Done,
    /// No upstream and several remotes: the caller asks which one, then calls `publish`.
    NeedsRemote(Vec<String>),
    /// Rejected because this branch was rewritten (rebase, reset): only a force push publishes it, after a confirmation.
    Rewritten,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombineHow {
    Merge,
    Rebase,
}

// No timeout: a connection, a hook or a large pack may take as long as it takes, and closing the window cancels the run. The
// messages are English because the code reads them (a conflict, a rejected push).
fn network() -> RunOptions {
    RunOptions { timeout: None, english: true, ..RunOptions::default() }
}

fn said(error: &GitError, needles: &[&str]) -> bool {
    let text = format!("{}\n{}", error.stderr, error.stdout).to_lowercase();
    needles.iter().any(|needle| text.contains(needle))
}

// A line such as " ! [rejected]        main -> main (fetch first)" in what the push printed.
fn rejected(error: &GitError) -> bool {
    [error.stderr.as_str(), error.stdout.as_str()]
        .iter()
        .flat_map(|text| text.lines())
        .any(|line| line.trim_start().strip_prefix('!').is_some_and(|rest| rest.trim_start().starts_with("[rejected]")))
}

// Merge, rebase, cherry-pick and revert report conflicts on stdout with a non-zero exit.
fn is_conflict(error: &GitError) -> bool {
    said(error, &["conflict", "automatic merge failed", "could not apply"])
}

fn guard_conflicts<T>(label: &str, step: impl FnOnce() -> Result<T, GitError>) -> Result<T, ActionError> {
    step().map_err(|error| {
        if is_conflict(&error) {
            ActionError::refused(format!(
                "{label} stopped on conflicts. Resolve them in the Changes page and commit; to give up, run git merge --abort or git rebase --abort in a terminal."
            ))
        } else {
            error.into()
        }
    })
}

pub fn current_branch(git: &Git) -> Option<String> {
    git.probe(&["symbolic-ref", "--short", "-q", "HEAD"]).map(|name| name.trim().to_string()).filter(|name| !name.is_empty())
}

fn require_branch(git: &Git, doing: &str) -> Result<String, ActionError> {
    current_branch(git).ok_or_else(|| ActionError::refused(format!("Check out a branch before {doing}.")))
}

/// The upstream of the branch checked out, such as `origin/main`.
pub fn upstream_of(git: &Git) -> Option<String> {
    git.probe(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]).map(|name| name.trim().to_string()).filter(|name| !name.is_empty())
}

pub fn list_remotes(git: &Git) -> Vec<String> {
    git.probe(&["remote"]).unwrap_or_default().lines().map(str::trim).filter(|name| !name.is_empty()).map(String::from).collect()
}

/// Every remote, and the remote branches deleted there dropped.
pub fn fetch_all(git: &Git) -> Result<(), ActionError> {
    git.run_with(&["fetch", "--all", "--prune"], RunOptions { timeout: None, ..RunOptions::default() })?;
    Ok(())
}

pub fn pull(git: &Git) -> Result<PullOutcome, ActionError> {
    let branch = require_branch(git, "pulling")?;
    if upstream_of(git).is_none() {
        return Err(ActionError::refused(format!("{branch} has no upstream branch, so there is nothing to pull. Push it first to publish it.")));
    }
    match guard_conflicts("Pull", || git.run_with(&["pull"], network())) {
        Ok(_) => Ok(PullOutcome::Done),
        Err(ActionError::Git(error)) if said(&error, &["divergent branches", "reconcile"]) => Ok(PullOutcome::Diverged),
        Err(error) => Err(error),
    }
}

/// The fetch of the failed pull already brought the remote commits in, so combining them is local.
pub fn combine_with_upstream(git: &Git, how: CombineHow) -> Result<(), ActionError> {
    let args: &[&str] = match how {
        CombineHow::Merge => &["merge", "--no-edit", "@{u}", "--"],
        CombineHow::Rebase => &["rebase", "@{u}", "--"],
    };
    guard_conflicts("Pull", || git.run_with(args, network()))?;
    Ok(())
}

// The upstream's tip is a commit this branch used to point at and is not in it any more: the history was rewritten here by a rebase
// or a reset. A branch that merely fell behind still has that tip below it.
fn rewritten_since_push(git: &Git, branch: &str) -> bool {
    let Some(tip) = git.probe(&["rev-parse", "--verify", "--quiet", "@{u}"]).map(|text| text.trim().to_string()).filter(|tip| !tip.is_empty()) else {
        return false;
    };
    if git.probe(&["merge-base", "--is-ancestor", &tip, "HEAD"]).is_some() {
        return false;
    }
    let reflog = format!("refs/heads/{branch}");
    git.probe(&["rev-list", "--walk-reflogs", &reflog]).is_some_and(|text| text.lines().any(|line| line == tip))
}

pub fn push(git: &Git) -> Result<PushOutcome, ActionError> {
    let branch = require_branch(git, "pushing")?;
    if upstream_of(git).is_some() {
        return match git.run_with(&["push"], network()) {
            Ok(_) => Ok(PushOutcome::Done),
            Err(error) if rejected(&error) => {
                if rewritten_since_push(git, &branch) {
                    Ok(PushOutcome::Rewritten)
                } else {
                    Err(ActionError::refused("The remote has commits you do not have. Pull first, then push again."))
                }
            }
            Err(error) => Err(error.into()),
        };
    }
    let remotes = list_remotes(git);
    match remotes.as_slice() {
        [] => Err(ActionError::refused("This repository has no remote.")),
        [only] => publish(git, only).map(|()| PushOutcome::Done),
        _ => Ok(PushOutcome::NeedsRemote(remotes)),
    }
}

/// Pushes the branch checked out to `remote` and makes it its upstream. `remote` must be one the repository has.
pub fn publish(git: &Git, remote: &str) -> Result<(), ActionError> {
    let branch = require_branch(git, "pushing")?;
    if !list_remotes(git).iter().any(|known| known == remote) {
        return Err(ActionError::refused(format!("{remote} is not a remote of this repository.")));
    }
    git.run_with(&["push", "--set-upstream", "--", remote, &branch], network())?;
    Ok(())
}

/// Refuses if somebody else pushed since the last fetch.
pub fn force_push_with_lease(git: &Git) -> Result<(), ActionError> {
    let branch = require_branch(git, "pushing")?;
    let config = |key: &str| git.probe(&["config", "--get", &format!("branch.{branch}.{key}")]).map(|text| text.trim().to_string()).unwrap_or_default();
    let (remote, merge) = (config("remote"), config("merge"));
    if remote.is_empty() || merge.is_empty() {
        return Err(ActionError::refused(format!("{branch} has no upstream branch to force push to.")));
    }
    let refspec = format!("{branch}:{merge}");
    git.run_with(&["push", "--force-with-lease", "--", &remote, &refspec], network()).map(drop).map_err(|error| {
        if said(&error, &["stale info"]) || rejected(&error) {
            ActionError::refused(format!(
                "Somebody else pushed to {remote} since your last fetch, so the force push was refused. Fetch, look at what changed, then push again."
            ))
        } else {
            error.into()
        }
    })
}

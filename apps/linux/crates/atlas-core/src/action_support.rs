//! What the write actions share: git's messages read in English, whether a failed run stopped on conflicts, and the guards of a history
//! action. Ported from action-support.swift.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::operation::read_operation;

// No timeout: a connection, a hook or a large pack may take as long as it takes, and closing the window cancels the run. The
// messages are English because the code reads them (a conflict, a rejected push).
pub(crate) fn network() -> RunOptions {
    RunOptions { timeout: None, english: true, ..RunOptions::default() }
}

pub(crate) fn said(error: &GitError, needles: &[&str]) -> bool {
    let text = format!("{}\n{}", error.stderr, error.stdout).to_lowercase();
    needles.iter().any(|needle| text.contains(needle))
}

// Merge, rebase, cherry-pick and revert report conflicts on stdout with a non-zero exit.
pub(crate) fn is_conflict(error: &GitError) -> bool {
    said(error, &["conflict", "automatic merge failed", "could not apply"])
}

/// A run that stops on conflicts leaves the operation half done for the person to finish: that is told as such and not as a failure.
pub(crate) fn guard_conflicts<T>(label: &str, step: impl FnOnce() -> Result<T, GitError>) -> Result<T, ActionError> {
    step().map_err(|error| {
        if is_conflict(&error) {
            ActionError::refused(format!(
                "{label} stopped on conflicts. Resolve them in the Changes page, then continue or abort."
            ))
        } else {
            error.into()
        }
    })
}

/// Git refuses a checkout or a reset that would overwrite local changes; this says what to do about it.
pub(crate) fn explain_local_changes<T>(step: impl FnOnce() -> Result<T, GitError>) -> Result<T, ActionError> {
    step().map_err(|error| {
        if said(
            &error,
            &["not uptodate", "would be overwritten", "cannot merge", "please commit your changes or stash"],
        ) {
            let said = error.message();
            ActionError::refused(format!(
                "{}. Commit or stash your local changes, then try again.",
                said.trim_end_matches('.')
            ))
        } else {
            error.into()
        }
    })
}

pub fn current_branch(git: &Git) -> Option<String> {
    git.probe(&["symbolic-ref", "--short", "-q", "HEAD"])
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
}

pub(crate) fn require_branch(git: &Git, doing: &str) -> Result<String, ActionError> {
    current_branch(git).ok_or_else(|| ActionError::refused(format!("Check out a branch before {doing}.")))
}

/// A stopped merge, rebase, cherry-pick or revert has to be finished or aborted before anything moves the branch again.
pub fn guard_no_operation(git: &Git) -> Result<(), ActionError> {
    match read_operation(git) {
        Some(kind) => Err(ActionError::refused(format!("A {} is in progress. Finish or abort it first.", kind.name()))),
        None => Ok(()),
    }
}

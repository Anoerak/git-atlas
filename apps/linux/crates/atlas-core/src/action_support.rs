//! What the write actions share: git's messages read in English, whether a failed run stopped on conflicts, and the guards of a history
//! action. Ported from action-support.swift.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::operation::{OperationKind, read_operation};
use crate::text::{n_, tl};
use crate::tlf;

// What is said when a run stops on conflicts: one sentence for each action, so that no word is put into another.
pub(crate) const PULL_STOPPED: &str =
    n_("Pull stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
pub(crate) const MERGE_STOPPED: &str =
    n_("Merge stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
pub(crate) const REBASE_STOPPED: &str =
    n_("Rebase stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
pub(crate) const CHERRY_PICK_STOPPED: &str =
    n_("Cherry-pick stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
pub(crate) const REVERT_STOPPED: &str =
    n_("Revert stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
pub(crate) const MOVE_STOPPED: &str =
    n_("Move stopped on conflicts. Resolve them in the Changes page, then continue or abort.");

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
pub(crate) fn guard_conflicts<T>(stopped: &str, step: impl FnOnce() -> Result<T, GitError>) -> Result<T, ActionError> {
    step().map_err(|error| if is_conflict(&error) { ActionError::refused(tl(stopped)) } else { error.into() })
}

/// Git refuses a checkout or a reset that would overwrite local changes; this says what to do about it.
pub(crate) fn explain_local_changes<T>(step: impl FnOnce() -> Result<T, GitError>) -> Result<T, ActionError> {
    step().map_err(|error| {
        if said(
            &error,
            &["not uptodate", "would be overwritten", "cannot merge", "please commit your changes or stash"],
        ) {
            let message = error.message();
            ActionError::refused(tlf!(
                "{message}. Commit or stash your local changes, then try again.",
                message = message.trim_end_matches('.')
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

/// `without` is the whole sentence said when no branch is checked out.
pub(crate) fn require_branch(git: &Git, without: &str) -> Result<String, ActionError> {
    current_branch(git).ok_or_else(|| ActionError::refused(tl(without)))
}

/// A stopped merge, rebase, cherry-pick or revert has to be finished or aborted before anything moves the branch again.
pub fn guard_no_operation(git: &Git) -> Result<(), ActionError> {
    match read_operation(git) {
        Some(kind) => Err(ActionError::refused(tl(match kind {
            OperationKind::Merge => n_("A merge is in progress. Finish or abort it first."),
            OperationKind::Rebase => n_("A rebase is in progress. Finish or abort it first."),
            OperationKind::CherryPick => n_("A cherry-pick is in progress. Finish or abort it first."),
            OperationKind::Revert => n_("A revert is in progress. Finish or abort it first."),
        }))),
        None => Ok(()),
    }
}

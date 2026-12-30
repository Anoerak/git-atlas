//! Port of operation-actions.swift: continue or abort a merge, rebase, cherry-pick or revert that git stopped in.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::operation::{OperationKind, read_operation};
use crate::rebase_run::remove_rebase_files;
use crate::text::n_;

/// Continues a stopped operation. The editor is turned off, so a rebase or a merge keeps its message and never waits for one.
/// Refused while a file is still unmerged: continuing then only makes git complain.
pub fn continue_operation(git: &Git, kind: OperationKind) -> Result<(), ActionError> {
    let unmerged = git.run(&["diff", "--name-only", "--diff-filter=U"])?;
    if !unmerged.trim().is_empty() {
        return Err(ActionError::refused("Resolve the files in conflict first."));
    }
    let options = RunOptions {
        timeout: None,
        env: vec![("GIT_EDITOR".into(), "true".into()), ("GIT_SEQUENCE_EDITOR".into(), "true".into())],
        ..RunOptions::default()
    };
    git.run_with(&[kind.name(), "--continue"], options)?;
    if kind == OperationKind::Rebase && read_operation(git).is_none() {
        remove_rebase_files(git);
    }
    Ok(())
}

/// Restores the repository to how it was before the operation. Whatever was resolved by hand during it is thrown away.
pub fn abort_operation(git: &Git, kind: OperationKind) -> Result<(), ActionError> {
    git.run_with(&[kind.name(), "--abort"], RunOptions { timeout: None, ..RunOptions::default() })?;
    if kind == OperationKind::Rebase {
        remove_rebase_files(git);
    }
    Ok(())
}

/// What the confirmation says under the question "Abort the <operation>?", so the window and the notch ask the same thing.
pub fn abort_warning(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::Rebase => n_(
            "The branch goes back to how it was before the rebase started, and what you resolved so far is thrown away.",
        ),
        OperationKind::Merge => {
            n_("The files go back to how they were before the merge, and what you resolved so far is thrown away.")
        }
        OperationKind::CherryPick => {
            n_("Nothing from the cherry-pick is kept, and what you resolved so far is thrown away.")
        }
        OperationKind::Revert => n_("Nothing from the revert is kept, and what you resolved so far is thrown away."),
    }
}

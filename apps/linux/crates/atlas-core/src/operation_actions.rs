//! Port of operation-actions.swift: continue or abort a merge, rebase, cherry-pick or revert that git stopped in.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::operation::{OperationKind, read_operation};
use crate::rebase_run::remove_rebase_files;
use crate::text::{n_, tl};

/// Continues a stopped operation. The editor is turned off, so a rebase or a merge keeps its message and never waits for one.
/// Refused while a file is still unmerged: continuing then only makes git complain.
pub fn continue_operation(git: &Git, kind: OperationKind) -> Result<(), ActionError> {
    let unmerged = git.run(&["diff", "--name-only", "--diff-filter=U"])?;
    if !unmerged.trim().is_empty() {
        return Err(ActionError::refused(tl("Resolve the files in conflict first.")));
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

/// What is said about a stopped operation. A whole sentence for each: its name does not slot into every language.
pub struct OperationWords {
    pub title: &'static str,
    pub proceed: &'static str,
    pub abort: &'static str,
    pub ask: &'static str,
    pub hint: &'static str,
}

pub fn operation_words(kind: OperationKind) -> OperationWords {
    match kind {
        OperationKind::Merge => OperationWords {
            title: n_("A merge is in progress"),
            proceed: n_("Continue the merge"),
            abort: n_("Abort merge"),
            ask: n_("Abort the merge?"),
            hint: n_("Abort the merge. Asks first."),
        },
        OperationKind::Rebase => OperationWords {
            title: n_("A rebase is in progress"),
            proceed: n_("Continue the rebase"),
            abort: n_("Abort rebase"),
            ask: n_("Abort the rebase?"),
            hint: n_("Abort the rebase. Asks first."),
        },
        OperationKind::CherryPick => OperationWords {
            title: n_("A cherry-pick is in progress"),
            proceed: n_("Continue the cherry-pick"),
            abort: n_("Abort cherry-pick"),
            ask: n_("Abort the cherry-pick?"),
            hint: n_("Abort the cherry-pick. Asks first."),
        },
        OperationKind::Revert => OperationWords {
            title: n_("A revert is in progress"),
            proceed: n_("Continue the revert"),
            abort: n_("Abort revert"),
            ask: n_("Abort the revert?"),
            hint: n_("Abort the revert. Asks first."),
        },
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_names_its_own_operation() {
        for kind in [OperationKind::Merge, OperationKind::Rebase, OperationKind::CherryPick, OperationKind::Revert] {
            let words = operation_words(kind);
            for text in [words.title, words.proceed, words.abort, words.ask, words.hint] {
                assert!(text.contains(kind.name()), "{text}");
            }
        }
    }
}

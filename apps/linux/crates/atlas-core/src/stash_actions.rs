//! The three entries of the menu of a stash: apply, pop and drop. The stash is found again by its commit when the action runs, because
//! the number in `stash@{n}` moves when another stash is made or dropped: a menu opened a minute ago must not act on another stash.

use crate::action_error::ActionError;
use crate::action_support::{explain_local_changes, is_conflict};
use crate::git::{Git, RunOptions};
use crate::stash::{STASH_FORMAT, parse_stashes};
use crate::text::tl;

fn english() -> RunOptions {
    RunOptions { english: true, ..RunOptions::default() }
}

/// Where the stash made as this commit is listed now.
pub fn reference_of(git: &Git, hash: &str) -> Result<String, ActionError> {
    let format = format!("--format={STASH_FORMAT}");
    let listed = git.run(&["stash", "list", &format])?;
    parse_stashes(&listed).into_iter().find(|stash| stash.hash == hash).map(|stash| stash.reference).ok_or_else(|| {
        ActionError::refused(tl("That stash is not in the list any more: it was applied or dropped meanwhile."))
    })
}

fn restore(git: &Git, verb: &str, hash: &str) -> Result<(), ActionError> {
    let reference = reference_of(git, hash)?;
    match explain_local_changes(|| git.run_with(&["stash", verb, &reference], english()).map(drop)) {
        Err(ActionError::Git(error)) if is_conflict(&error) => Err(ActionError::refused(tl(
            "Applying the stash stopped on conflicts. Resolve them in the Changes page; the stash is still in the list.",
        ))),
        other => other,
    }
}

/// Puts the changes of the stash back and keeps the stash.
pub fn apply_stash(git: &Git, hash: &str) -> Result<(), ActionError> {
    restore(git, "apply", hash)
}

/// Puts the changes back and drops the stash; when that stops on conflicts git keeps the stash.
pub fn pop_stash(git: &Git, hash: &str) -> Result<(), ActionError> {
    restore(git, "pop", hash)
}

pub fn drop_stash(git: &Git, hash: &str) -> Result<(), ActionError> {
    let reference = reference_of(git, hash)?;
    git.run(&["stash", "drop", &reference])?;
    Ok(())
}

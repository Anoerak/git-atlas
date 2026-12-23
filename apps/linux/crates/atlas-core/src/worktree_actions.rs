// Port of the stage, unstage and commit actions of worktree-actions.swift.

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;

// The paths go to git on stdin, separated by NUL, so that a long list cannot exceed the limit on arguments and a name is never
// taken for an option. GIT_LITERAL_PATHSPECS makes `*` and `[` plain characters: the file named `*.rs` is one file.
fn with_paths(git: &Git, verb: &[&str], paths: &[String]) -> Result<(), GitError> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = verb.to_vec();
    args.extend(["--pathspec-from-file=-", "--pathspec-file-nul"]);
    let stdin = paths.join("\0").into_bytes();
    let options = RunOptions { stdin: Some(stdin), env: vec![("GIT_LITERAL_PATHSPECS".into(), "1".into())], ..RunOptions::default() };
    git.run_with(&args, options).map(drop)
}

pub fn stage(git: &Git, paths: &[String]) -> Result<(), GitError> {
    with_paths(git, &["add"], paths)
}

pub fn unstage(git: &Git, paths: &[String]) -> Result<(), GitError> {
    with_paths(git, &["reset", "-q"], paths)
}

/// With `amend` and an empty message the old message stays. No timeout: a hook may run for as long as it likes.
pub fn commit(git: &Git, message: &str, amend: bool) -> Result<(), ActionError> {
    let text = message.trim();
    if text.is_empty() && !amend {
        return Err(ActionError::refused("Enter a commit message."));
    }
    if !amend && !has_staged(git)? {
        return Err(ActionError::refused("Nothing is staged. Stage some changes first."));
    }
    let mut args = vec!["commit"];
    if amend {
        args.push("--amend");
    }
    if text.is_empty() {
        args.push("--no-edit");
    } else {
        args.extend(["-F", "-"]);
    }
    let options = RunOptions { stdin: Some(text.as_bytes().to_vec()), timeout: None, ..RunOptions::default() };
    git.run_with(&args, options)?;
    Ok(())
}

// `git diff --cached --quiet` answers with its exit code: 1 when something is staged, 0 when nothing is.
fn has_staged(git: &Git) -> Result<bool, GitError> {
    match git.run(&["diff", "--cached", "--quiet"]) {
        Ok(_) => Ok(false),
        Err(error) if error.code == Some(1) => Ok(true),
        Err(error) => Err(error),
    }
}

/// The whole message of a commit as it was written, for amending.
pub fn commit_message(git: &Git, hash: &str) -> Option<String> {
    let text = git.probe(&["log", "-1", "--format=%B", hash, "--"])?;
    Some(text.trim().to_string())
}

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
    let options = RunOptions {
        stdin: Some(stdin),
        env: vec![("GIT_LITERAL_PATHSPECS".into(), "1".into())],
        ..RunOptions::default()
    };
    git.run_with(&args, options).map(drop)
}

pub fn stage(git: &Git, paths: &[String]) -> Result<(), GitError> {
    with_paths(git, &["add"], paths)
}

pub fn unstage(git: &Git, paths: &[String]) -> Result<(), GitError> {
    with_paths(git, &["reset", "-q"], paths)
}

/// A file the person asked to throw away: what is lost depends on whether git knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardTarget {
    pub path: String,
    pub untracked: bool,
}

// The names come from git's own status, but a path that leaves the repository or names git's folder is never touched.
fn path_problem(path: &str) -> Option<&'static str> {
    if path.is_empty() || path.contains('\0') {
        Some("A file has no usable name")
    } else if path.starts_with('/') || path.split('/').any(|part| part == ".." || part == ".git") {
        Some("A file outside the repository, or inside git's own folder, is not touched")
    } else {
        None
    }
}

const CLEAN_CHUNK: usize = 100;

/// Puts the tracked files back as the index has them (what is staged stays staged) and deletes the untracked ones. Nothing can be undone.
pub fn discard(git: &Git, targets: &[DiscardTarget]) -> Result<(), ActionError> {
    if let Some((target, why)) = targets.iter().find_map(|target| path_problem(&target.path).map(|why| (target, why))) {
        return Err(ActionError::refused(format!("{why}: {}", target.path.escape_debug())));
    }
    let tracked: Vec<String> =
        targets.iter().filter(|target| !target.untracked).map(|target| target.path.clone()).collect();
    let untracked: Vec<&str> =
        targets.iter().filter(|target| target.untracked).map(|target| target.path.as_str()).collect();
    with_paths(git, &["checkout"], &tracked)?;
    for chunk in untracked.chunks(CLEAN_CHUNK) {
        let mut args = vec!["clean", "-f", "-q", "--"];
        args.extend(chunk);
        git.run_with(
            &args,
            RunOptions { env: vec![("GIT_LITERAL_PATHSPECS".into(), "1".into())], ..RunOptions::default() },
        )?;
    }
    Ok(())
}

const NAMED: usize = 8;

/// What is asked before a discard: the heading, and the body that names the files (up to eight) and says what cannot be undone.
pub fn discard_question(targets: &[DiscardTarget]) -> (String, String) {
    let heading = match targets {
        [only] => format!("Discard changes to {}?", only.path),
        _ => format!("Discard changes to {} files?", targets.len()),
    };
    let detail = if targets.iter().any(|target| target.untracked) {
        "Untracked files are deleted. This cannot be undone."
    } else {
        "This cannot be undone."
    };
    if targets.len() < 2 {
        return (heading, detail.to_string());
    }
    let mut names: Vec<String> = targets
        .iter()
        .take(NAMED)
        .map(|target| if target.untracked { format!("{} (untracked)", target.path) } else { target.path.clone() })
        .collect();
    if targets.len() > NAMED {
        names.push(format!("and {} more", targets.len() - NAMED));
    }
    (heading, format!("{}\n\n{detail}", names.join("\n")))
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

// Port of the stage, unstage and commit actions of worktree-actions.swift.

use std::fs;
use std::path::Path;

use crate::action_error::ActionError;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::status::{ChangeStatus, FileChange};
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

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

/// A file the person asked to throw away: what is lost depends on how git knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardTarget {
    pub path: String,
    pub untracked: bool,
    /// Added with `git add -N`, or the new name of such a rename or copy: there is no content to go back to.
    pub added: bool,
    /// The name a renamed file goes back to.
    pub old_path: Option<String>,
}

impl DiscardTarget {
    /// A file of the Changes or the Untracked group. In the working tree only `git add -N` makes git report A, R or C.
    pub fn new(file: &FileChange, untracked: bool) -> Self {
        let added = !untracked && matches!(file.status, ChangeStatus::A | ChangeStatus::R | ChangeStatus::C);
        // A file renamed in the index and edited since carries the old name too, which is not to be restored.
        let old_path = file.old_path.clone().filter(|_| !untracked && file.status == ChangeStatus::R);
        Self { path: file.path.clone(), untracked, added, old_path }
    }
}

// The names come from git's own status, but a path that leaves the repository or names git's folder is never touched.
fn path_problem(path: &str) -> Option<&'static str> {
    if path.is_empty() || path.contains('\0') {
        Some(n_("A file has no usable name"))
    } else if path.starts_with('/') || path.split('/').any(|part| part == ".." || part == ".git") {
        Some(n_("A file outside the repository, or inside git's own folder, is not touched"))
    } else {
        None
    }
}

// What bringing a file back would delete: a folder at its name, or a file (a link is one) where one of its folders was. The flag is
// true for a folder.
fn in_the_way<'a>(root: &Path, path: &'a str) -> Option<(&'a str, bool)> {
    for end in path.match_indices('/').map(|(at, _)| at).chain([path.len()]) {
        // Nothing here, so nothing below it either.
        let found = fs::symlink_metadata(root.join(&path[..end])).ok()?;
        if found.is_dir() != (end < path.len()) {
            return Some((&path[..end], found.is_dir()));
        }
    }
    None
}

// A submodule is a folder by nature, and restoring it deletes nothing: the index holds a commit at its name (mode 160000).
fn is_submodule(git: &Git, path: &str) -> Result<bool, GitError> {
    let env = vec![("GIT_LITERAL_PATHSPECS".into(), "1".into())];
    let entries =
        git.run_with(&["ls-files", "--stage", "-z", "--", path], RunOptions { env, ..RunOptions::default() })?;
    Ok(entries
        .split('\0')
        .filter_map(|entry| entry.split_once('\t'))
        .any(|(info, name)| name == path && info.starts_with("160000 ")))
}

// `git checkout` deletes what stands in the way of a name it brings back, `git clean` empties a folder it is given, and
// `git rm` deletes through a folder that became a link. Git has no copy of any of it.
fn refuse_to_delete_more(git: &Git, restored: &[String], deleted: &[&str]) -> Result<(), ActionError> {
    // A name ending in a slash is a repository of its own, which clean leaves alone.
    for name in deleted.iter().filter(|name| !name.ends_with('/')) {
        if let Some((at, folder)) = in_the_way(git.cwd(), name) {
            return Err(ActionError::refused(if folder {
                tlf!("Nothing was discarded: {path} is a folder now. Look at it again before discarding.", path = at)
            } else {
                tlf!("Nothing was discarded: {path} is a file now. Look at it again before discarding.", path = at)
            }));
        }
    }
    for name in restored {
        let Some((at, folder)) = in_the_way(git.cwd(), name) else { continue };
        if folder && is_submodule(git, name)? {
            continue;
        }
        return Err(ActionError::refused(if folder {
            tlf!(
                "Nothing was discarded: restoring {name} would delete the folder now at {path}. Move it first.",
                name = name,
                path = at
            )
        } else {
            tlf!(
                "Nothing was discarded: restoring {name} would delete the file now at {path}. Move it first.",
                name = name,
                path = at
            )
        }));
    }
    Ok(())
}

const CLEAN_CHUNK: usize = 100;

/// Puts the tracked files back as the index has them (what is staged stays staged) and deletes the new ones: the untracked
/// and those added with `git add -N`. Nothing can be undone.
pub fn discard(git: &Git, targets: &[DiscardTarget]) -> Result<(), ActionError> {
    let mut names = targets.iter().flat_map(|target| std::iter::once(&target.path).chain(&target.old_path));
    if let Some((name, why)) = names.find_map(|name| path_problem(name).map(|why| (name, why))) {
        return Err(ActionError::refused(format!("{}: {}", tl(why), name.escape_debug())));
    }
    let added: Vec<String> = targets.iter().filter(|target| target.added).map(|target| target.path.clone()).collect();
    let tracked: Vec<String> = targets
        .iter()
        .filter(|target| !target.added && !target.untracked)
        .map(|target| &target.path)
        .chain(targets.iter().filter_map(|target| target.old_path.as_ref()))
        .cloned()
        .collect();
    let untracked: Vec<&str> =
        targets.iter().filter(|target| target.untracked).map(|target| target.path.as_str()).collect();
    // Every name is checked before anything is touched.
    let deleted: Vec<&str> = added.iter().map(String::as_str).chain(untracked.iter().copied()).collect();
    refuse_to_delete_more(git, &tracked, &deleted)?;
    // The old names come back first, so that a new file is never deleted when they cannot.
    with_paths(git, &["checkout"], &tracked)?;
    // `git checkout` would empty a file added with `git add -N` and keep it listed, so git removes those.
    with_paths(git, &["rm", "-f", "-q"], &added)?;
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
        [only] => tlf!("Discard changes to {path}?", path = only.path),
        _ => tlnf!("Discard changes to {count} file?", "Discard changes to {count} files?", targets.len()),
    };
    let detail = if targets.iter().any(|target| target.added) {
        tl("New files are deleted. This cannot be undone.")
    } else if targets.iter().any(|target| target.untracked) {
        tl("Untracked files are deleted. This cannot be undone.")
    } else {
        tl("This cannot be undone.")
    };
    if targets.len() < 2 {
        return (heading, detail);
    }
    let mut names: Vec<String> = targets
        .iter()
        .take(NAMED)
        .map(|target| match (target.untracked, target.added) {
            (true, _) => tlf!("{path} (untracked)", path = target.path),
            (_, true) => tlf!("{path} (new)", path = target.path),
            _ => target.path.clone(),
        })
        .collect();
    if targets.len() > NAMED {
        names.push(tlf!("and {count} more", count = targets.len() - NAMED));
    }
    (heading, format!("{}\n\n{detail}", names.join("\n")))
}

/// With `amend` and an empty message the old message stays. No timeout: a hook may run for as long as it likes.
pub fn commit(git: &Git, message: &str, amend: bool) -> Result<(), ActionError> {
    let text = message.trim();
    if text.is_empty() && !amend {
        return Err(ActionError::refused(tl("Enter a commit message.")));
    }
    if !amend && !has_staged(git)? {
        return Err(ActionError::refused(tl("Nothing is staged. Stage some changes first.")));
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

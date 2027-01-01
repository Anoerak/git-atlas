// Port of read-diff.swift: the diff of one file between the sides the VS Code extension compares, the index against HEAD or the
// working tree against the index. An untracked file and a conflicted one are read from the working tree, since git has no two-sided
// diff for them.

use std::fs;
use std::io::Read;

use crate::diff_model::{DiffHunk, DiffLine, DiffLineKind, DiffTarget, FileDiff};
use crate::git::Git;
use crate::git_error::GitError;
use crate::parse_diff::{MAX_DIFF_LINES, parse_diff};
use crate::revision::{is_revision, refused};
use crate::status::FileChange;
use crate::text::{n_, tl};
use crate::tlnf;

const MAX_WORKTREE_BYTES: u64 = 2 * 1024 * 1024;

fn paths(file: &FileChange) -> Vec<&str> {
    let mut paths = Vec::new();
    for path in file.old_path.iter().chain(std::iter::once(&file.path)) {
        if !paths.contains(&path.as_str()) {
            paths.push(path.as_str());
        }
    }
    paths
}

/// The text of `git diff` for a file whose two sides git can compare, None for one that is read from the working tree.
pub fn diff_text(git: &Git, target: &DiffTarget) -> Result<Option<String>, GitError> {
    let file = target.file();
    let mut args = vec!["-c", "core.quotepath=off"];
    match target {
        DiffTarget::Untracked(_) | DiffTarget::Conflicted(_) | DiffTarget::Remote { .. } => return Ok(None),
        DiffTarget::Range { base, head, .. } => {
            if !is_revision(base) || head.as_deref().is_some_and(|head| !is_revision(head)) {
                return Err(refused("diff", base));
            }
            args.extend(["diff", "--no-color", "--no-ext-diff", "--no-textconv", "-M", base]);
            args.extend(head.as_deref());
            args.push("--");
        }
        DiffTarget::Staged(_) => {
            args.extend(["diff", "--no-color", "--no-ext-diff", "--no-textconv", "-M", "--cached", "--"])
        }
        DiffTarget::Unstaged(_) => args.extend(["diff", "--no-color", "--no-ext-diff", "--no-textconv", "-M", "--"]),
        DiffTarget::Commit { hash, parent, .. } => {
            if !is_revision(hash) || parent.as_deref().is_some_and(|parent| !is_revision(parent)) {
                return Err(refused("diff", hash));
            }
            // A root commit has no parent to diff against: `show --root` gives its files as added.
            match parent {
                Some(parent) => {
                    args.extend(["diff", "--no-color", "--no-ext-diff", "--no-textconv", "-M", parent, hash, "--"])
                }
                None => args.extend([
                    "show",
                    "--format=",
                    "--root",
                    "--no-color",
                    "--no-ext-diff",
                    "--no-textconv",
                    "-M",
                    hash,
                    "--",
                ]),
            }
        }
    }
    args.extend(paths(file));
    git.run(&args).map(Some)
}

pub fn read_diff(git: &Git, target: &DiffTarget) -> Result<FileDiff, GitError> {
    let file = target.file();
    match diff_text(git, target)? {
        Some(text) => Ok(parse_diff(&text, &file.path, file.old_path.as_deref(), MAX_DIFF_LINES)),
        // The host sends the patch of a remote file; git here has nothing to read for it.
        None if matches!(target, DiffTarget::Remote { .. }) => {
            Ok(note(&file.path, n_("This file is read from the host, not from git")))
        }
        None => Ok(read_worktree_file(git, file, matches!(target, DiffTarget::Conflicted(_)))),
    }
}

fn note(path: &str, text: &str) -> FileDiff {
    let mut diff = FileDiff::new(path, None);
    diff.note = Some(tl(text));
    diff
}

fn is_conflict_marker(line: &str) -> bool {
    let marked = ["<<<<<<<", "|||||||", ">>>>>>>"]
        .iter()
        .any(|marker| line.starts_with(marker) && (line.chars().count() == 7 || line.chars().nth(7) == Some(' ')));
    marked || line == "======="
}

/// A file of the working tree as added lines, or with its conflict markers picked out. Only a regular file is read: a link shows
/// where it points, as git does, and a pipe or a device is not opened at all, since reading one can block for ever.
fn read_worktree_file(git: &Git, file: &FileChange, conflicted: bool) -> FileDiff {
    let path = git.cwd().join(&file.path);
    let Ok(link) = fs::symlink_metadata(&path) else {
        return note(&file.path, n_("The file is not in the working tree"));
    };
    if link.file_type().is_symlink() {
        let target = fs::read_link(&path).map(|to| to.to_string_lossy().into_owned()).unwrap_or_default();
        return one_line_file(&file.path, &target, &tl("Link to a file or folder"));
    }
    if link.is_dir() {
        return note(&file.path, n_("A folder"));
    }
    if !link.is_file() {
        return note(&file.path, n_("Not a regular file"));
    }
    if link.len() > MAX_WORKTREE_BYTES {
        return note(&file.path, n_("File too large to show"));
    }
    let mut data = Vec::new();
    if fs::File::open(&path).and_then(|opened| opened.take(MAX_WORKTREE_BYTES + 1).read_to_end(&mut data)).is_err() {
        return note(&file.path, n_("The file cannot be read"));
    }
    if data.iter().take(8000).any(|byte| *byte == 0) {
        let mut diff = note(&file.path, n_("Binary file, not shown"));
        diff.binary = true;
        return diff;
    }
    let text = String::from_utf8_lossy(&data);
    if text.is_empty() {
        return note(&file.path, n_("Empty file"));
    }
    let mut lines: Vec<&str> = text.split('\n').collect();
    if text.ends_with('\n') {
        lines.pop();
    }
    let mut diff = FileDiff::new(&file.path, None);
    diff.truncated = lines.len() > MAX_DIFF_LINES;
    let rows = lines.iter().take(MAX_DIFF_LINES).enumerate().map(|(index, line)| {
        let marker = conflicted && is_conflict_marker(line);
        let kind = match (conflicted, marker) {
            (true, true) => DiffLineKind::Conflict,
            (true, false) => DiffLineKind::Context,
            _ => DiffLineKind::Added,
        };
        DiffLine { kind, old_number: None, new_number: Some(index as u32 + 1), text: (*line).to_string() }
    });
    let rows: Vec<DiffLine> = rows.collect();
    if !conflicted {
        diff.additions = lines.len() as u32;
    }
    let header = if conflicted {
        tl("Working tree file, with its conflict markers")
    } else {
        tlnf!("New file, {count} line", "New file, {count} lines", lines.len())
    };
    diff.hunks = vec![DiffHunk { header, section: String::new(), lines: rows }];
    diff
}

fn one_line_file(path: &str, text: &str, header: &str) -> FileDiff {
    let mut diff = FileDiff::new(path, None);
    diff.additions = 1;
    diff.hunks = vec![DiffHunk {
        header: header.into(),
        section: String::new(),
        lines: vec![DiffLine { kind: DiffLineKind::Added, old_number: None, new_number: Some(1), text: text.into() }],
    }];
    diff
}

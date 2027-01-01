//! Port of read-compare.swift: two refs side by side (what each has that the other does not, the files that differ) and what merging
//! one into the other would do. The names come from a picker, but a name that could pass for an option is refused all the same.

use crate::commit::CommitRecord;
use crate::compare_model::{CompareData, CompareMode, MergePreview, diff_revisions};
use crate::diff_files::read_diff_files;
use crate::git::Git;
use crate::git_error::{Failure, GitError};
use crate::parse_log::{LOG_FORMAT, parse_log};
use crate::status::FileChange;
use crate::tlf;

const LIST_LIMIT: usize = 200;
const INCOMING_LIST: usize = 5;
// What `git merge-tree` exits with when it does not know `--write-tree`, which git older than 2.38 does not.
const NO_WRITE_TREE: i32 = 129;

fn refused(name: &str) -> GitError {
    GitError {
        args: vec!["compare".into()],
        stdout: String::new(),
        stderr: format!("fatal: {}", tlf!("Not a valid ref: {name}", name = name)),
        code: Some(1),
        failure: Failure::Exited,
    }
}

/// The hash of the commit a branch, a tag or a commit name stands for.
fn resolve(git: &Git, name: &str) -> Result<String, GitError> {
    let plain =
        !name.is_empty() && !name.starts_with('-') && !name.chars().any(|c| c.is_control() || c.is_whitespace());
    let found = plain.then(|| git.probe(&["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")])).flatten();
    found.map(|text| text.trim().to_string()).filter(|hash| !hash.is_empty()).ok_or_else(|| refused(name))
}

fn joined<T>(handle: std::thread::ScopedJoinHandle<'_, T>) -> T {
    handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

fn list_commits(git: &Git, range: &str) -> Result<Vec<CommitRecord>, GitError> {
    let format = format!("--format={LOG_FORMAT}");
    let limit = format!("--max-count={LIST_LIMIT}");
    git.run(&["log", "-z", "--no-color", "--date-order", &limit, &format, range, "--"]).map(|text| parse_log(&text))
}

fn count_commits(git: &Git, range: &str) -> usize {
    git.probe(&["rev-list", "--count", range, "--"]).and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

fn total_lines(files: &[FileChange]) -> (u32, u32) {
    files.iter().fold((0, 0), |(added, removed), file| {
        (added + file.additions.unwrap_or(0), removed + file.deletions.unwrap_or(0))
    })
}

fn files_of(git: &Git, base: &str, target: &str, mode: CompareMode) -> Result<Vec<FileChange>, GitError> {
    let revisions = diff_revisions(base, target, mode);
    read_diff_files(git, &revisions.iter().map(String::as_str).collect::<Vec<_>>())
}

pub fn read_compare(git: &Git, base: &str, target: &str, mode: CompareMode) -> Result<CompareData, GitError> {
    let (base_hash, target_hash) = (resolve(git, base)?, resolve(git, target)?);
    let (ahead, behind) = (format!("{base}..{target}"), format!("{target}..{base}"));
    let (in_target, in_base, files, merge_base, counts) = std::thread::scope(|scope| {
        let in_target = scope.spawn(|| list_commits(git, &ahead));
        let in_base = scope.spawn(|| list_commits(git, &behind));
        let merge_base = scope.spawn(|| git.probe(&["merge-base", base, target]));
        let counts = scope.spawn(|| (count_commits(git, &ahead), count_commits(git, &behind)));
        let files = files_of(git, base, target, mode);
        (joined(in_target), joined(in_base), files, joined(merge_base), joined(counts))
    });
    let files = files?;
    let (additions, deletions) = total_lines(&files);
    let merge_base = merge_base.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    Ok(CompareData {
        base: base.into(),
        target: target.into(),
        base_hash,
        target_hash,
        mode,
        merge_base,
        only_in_target: in_target?,
        only_in_base: in_base?,
        target_count: counts.0,
        base_count: counts.1,
        files,
        additions,
        deletions,
    })
}

pub(crate) struct Trial {
    pub(crate) supported: bool,
    pub(crate) conflicts: Vec<String>,
    pub(crate) error: Option<String>,
}

/// The conflicted paths of `merge-tree --write-tree --name-only --no-messages -z`: its first record is the tree, which only a run that
/// stopped on conflicts prints on stdout of a failed run.
pub fn parse_conflicts(output: &str) -> Option<Vec<String>> {
    let (tree, rest) = output.split_once('\0')?;
    if !(40..=64).contains(&tree.len())
        || !tree.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return None;
    }
    let mut seen = Vec::new();
    for path in rest.split('\0').filter(|path| !path.is_empty()) {
        if !seen.iter().any(|known| known == path) {
            seen.push(path.to_string());
        }
    }
    Some(seen)
}

// Git prints conflicts on stdout and exits 1; an unknown option exits 129, which means git is older than 2.38.
pub(crate) fn try_merge(git: &Git, base: &str, target: &str) -> Trial {
    match git.run(&["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", base, target]) {
        Ok(_) => Trial { supported: true, conflicts: vec![], error: None },
        Err(error) if error.code == Some(NO_WRITE_TREE) => Trial { supported: false, conflicts: vec![], error: None },
        Err(error) => match (error.code, parse_conflicts(&error.stdout)) {
            (Some(1), Some(conflicts)) => Trial { supported: true, conflicts, error: None },
            _ => {
                let mut text = error.message();
                for prefix in ["fatal: ", "merge-tree: "] {
                    if let Some(rest) = text.strip_prefix(prefix) {
                        text = rest.to_string();
                    }
                }
                Trial { supported: true, conflicts: vec![], error: Some(text.trim().to_string()) }
            }
        },
    }
}

/// Works out what `git merge <target>` on `base` would do, without touching the index, the work tree or any ref.
pub fn read_merge_preview(git: &Git, base: &str, target: &str) -> Result<MergePreview, GitError> {
    resolve(git, base)?;
    resolve(git, target)?;
    let fast_forward = git.probe(&["merge-base", "--is-ancestor", base, target]).is_some();
    let range = format!("{base}..{target}");
    let triple = format!("{base}...{target}");
    let limit = format!("--max-count={INCOMING_LIST}");
    let (trial, incoming, count, files, dirty) = std::thread::scope(|scope| {
        let trial = scope.spawn(|| {
            if fast_forward {
                Trial { supported: true, conflicts: vec![], error: None }
            } else {
                try_merge(git, base, target)
            }
        });
        let incoming = scope.spawn(|| git.run(&["log", "--format=%H", &limit, &range, "--"]));
        let count = scope.spawn(|| count_commits(git, &range));
        // Unrelated histories have no merge base to diff from; `try_merge` already says why.
        let files = scope.spawn(|| read_diff_files(git, &[&triple]).unwrap_or_default());
        let dirty = crate::status::read_parsed_status(git);
        (joined(trial), joined(incoming), joined(count), joined(files), dirty)
    });
    let (listed, dirty) = (incoming?, dirty?);
    let (additions, deletions) = total_lines(&files);
    let touched: Vec<&str> = files
        .iter()
        .flat_map(|file| file.old_path.iter().chain(std::iter::once(&file.path)).map(String::as_str))
        .collect();
    let all: Vec<String> = dirty
        .staged
        .iter()
        .chain(&dirty.changed)
        .chain(&dirty.untracked)
        .chain(&dirty.conflicted)
        .map(|file| file.path.clone())
        .collect();
    Ok(MergePreview {
        supported: trial.supported,
        base: base.into(),
        target: target.into(),
        conflicts: trial.conflicts,
        error: trial.error,
        incoming: listed.lines().filter(|line| !line.is_empty()).map(String::from).collect(),
        incoming_count: count,
        files: files.len(),
        additions,
        deletions,
        fast_forward,
        overlap: all.iter().filter(|path| touched.contains(&path.as_str())).cloned().collect(),
        staged: dirty.staged.iter().map(|file| file.path.clone()).collect(),
        uncommitted: all.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicts_are_the_paths_after_the_tree_and_each_is_listed_once() {
        let tree = "a".repeat(40);
        assert_eq!(
            parse_conflicts(&format!("{tree}\0a.txt\0dir/b.txt\0a.txt\0")),
            Some(vec!["a.txt".into(), "dir/b.txt".into()])
        );
        assert_eq!(parse_conflicts(&format!("{tree}\0")), Some(vec![]));
        assert_eq!(parse_conflicts("not a tree\0a.txt\0"), None);
        assert_eq!(parse_conflicts(&format!("{}\0x\0", "A".repeat(40))), None);
        assert_eq!(parse_conflicts(""), None);
    }
}

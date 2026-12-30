// Port of readDiffFiles and emptyTree in read-commit.swift: the empty tree, and the files two revisions differ in with their counts.

use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::name_status::parse_name_status;
use crate::numstat::{parse_numstat, with_stats};
use crate::status::FileChange;

const FLAGS: [&str; 4] = ["-z", "-M", "--no-color", "--no-ext-diff"];

/// The base of a root commit. Asking git keeps this right for a repository that uses sha256.
pub fn empty_tree(git: &Git) -> Result<String, GitError> {
    let options = RunOptions { stdin: Some(Vec::new()), ..RunOptions::default() };
    git.run_with(&["hash-object", "-t", "tree", "--stdin"], options).map(|text| text.trim().to_string())
}

/// `revisions` are the arguments git diff takes: `a b`, or `a...b`. The two reads run side by side.
pub fn read_diff_files(git: &Git, revisions: &[&str]) -> Result<Vec<FileChange>, GitError> {
    let read = |kind: &str| {
        let mut args = vec!["diff", kind];
        args.extend(FLAGS);
        args.extend(revisions);
        args.push("--");
        git.run(&args)
    };
    let (names, stats) = std::thread::scope(|scope| {
        let stats = scope.spawn(|| read("--numstat"));
        let names = read("--name-status");
        (names, stats.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    });
    Ok(with_stats(parse_name_status(&names?), &parse_numstat(&stats?)))
}

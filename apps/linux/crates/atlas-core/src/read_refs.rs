use std::collections::HashSet;

use crate::git::Git;
use crate::git_error::GitError;
use crate::refs::{REFS_FORMAT, RefKind, RefRecord, parse_refs};
use crate::stash::{STASH_FORMAT, StashRecord, parse_stashes};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeadInfo {
    pub name: Option<String>,
    pub hash: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefsData {
    pub branches: Vec<RefRecord>,
    pub remotes: Vec<RefRecord>,
    pub remote_names: Vec<String>,
    pub tags: Vec<RefRecord>,
    pub stashes: Vec<StashRecord>,
    pub head: HeadInfo,
}

fn lines(text: Option<String>) -> Vec<String> {
    text.unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect()
}

fn clean(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty())
}

pub fn read_refs(git: &Git) -> Result<RefsData, GitError> {
    let format = format!("--format={REFS_FORMAT}");
    let refs_text = git.run(&["for-each-ref", &format, "refs/heads", "refs/remotes", "refs/tags"])?;
    let remote_names = lines(git.probe(&["remote"]));
    let stash_format = format!("--format={STASH_FORMAT}");
    let stash_text = git.probe(&["stash", "list", &stash_format]);
    let merged: HashSet<String> =
        lines(git.probe(&["for-each-ref", "--merged=HEAD", "--format=%(refname)", "refs/heads"])).into_iter().collect();

    let mut all = parse_refs(&refs_text, &remote_names);
    for record in all.iter_mut() {
        if record.kind == RefKind::Branch && !record.current && merged.contains(&record.full_name) {
            record.merged = true;
        }
    }
    let pick = |kind: RefKind| all.iter().filter(|record| record.kind == kind).cloned().collect::<Vec<_>>();
    Ok(RefsData {
        branches: pick(RefKind::Branch),
        remotes: pick(RefKind::Remote),
        remote_names,
        tags: pick(RefKind::Tag),
        stashes: parse_stashes(&stash_text.unwrap_or_default()),
        head: HeadInfo {
            name: clean(git.probe(&["symbolic-ref", "--short", "-q", "HEAD"])),
            hash: clean(git.probe(&["rev-parse", "--verify", "-q", "HEAD"])),
        },
    })
}

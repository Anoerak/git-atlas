use std::collections::HashSet;

use crate::git::Git;
use crate::git_error::GitError;
use crate::health_parse::{base_name_of, is_main_name};
use crate::health_read::{commit_of, detect_base};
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
    /// The branch that "merged" is measured against, such as "origin/main"; none when no main branch is found.
    pub merged_base: Option<String>,
}

fn lines(text: Option<String>) -> Vec<String> {
    text.unwrap_or_default().lines().map(str::trim).filter(|line| !line.is_empty()).map(String::from).collect()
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
    // "Merged" means merged into the main branch, as in Branch Health, not into the branch checked out.
    let base = detect_base(git, None, &remote_names);
    let base_tip = base.as_deref().and_then(|base| commit_of(git, base));
    let merged: HashSet<String> = base_tip
        .as_deref()
        .map(|tip| {
            lines(git.probe(&["for-each-ref", &format!("--merged={tip}"), "--format=%(refname)", "refs/heads"]))
                .into_iter()
                .collect()
        })
        .unwrap_or_default();
    let base_name = base_name_of(base.as_deref(), &remote_names);

    let mut all = parse_refs(&refs_text, &remote_names);
    for record in all.iter_mut() {
        // A branch at the commit of the main branch has nothing merged yet (it may have just been made), and a main branch is not
        // merged into itself.
        if record.kind == RefKind::Branch
            && !record.current
            && merged.contains(&record.full_name)
            && base_tip.as_deref() != Some(record.hash.as_str())
            && !is_main_name(&record.name, base_name.as_deref())
        {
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
        merged_base: base.filter(|_| base_tip.is_some()),
    })
}

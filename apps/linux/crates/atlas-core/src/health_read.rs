//! Port of read-health.swift: which branch the others are compared with, and the list itself.

use std::collections::HashSet;

use crate::git::Git;
use crate::git_error::GitError;
use crate::health_model::HealthData;
use crate::health_parse::{HEALTH_FORMAT, HealthInput, base_name_of, counts_format, parse_counts, parse_health};
use crate::remote_actions::list_remotes;

const FALLBACK_BASES: [&str; 4] = ["main", "master", "develop", "trunk"];

// The commit a ref points to; none when there is no such ref.
pub(crate) fn commit_of(git: &Git, name: &str) -> Option<String> {
    git.probe(&["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")])
        .map(|text| text.trim().to_string())
        .filter(|hash| !hash.is_empty())
}

/// The branch the others are compared with: the one the person chose, then the remote's default branch, then a branch with a common name.
pub fn detect_base(git: &Git, wanted: Option<&str>, remotes: &[String]) -> Option<String> {
    let mut ordered: Vec<&String> = remotes.iter().collect();
    ordered.sort_by_key(|remote| remote.as_str() != "origin");
    if let Some(wanted) = wanted.filter(|wanted| commit_of(git, wanted).is_some()) {
        return Some(wanted.to_string());
    }
    for remote in &ordered {
        let head = git
            .probe(&["symbolic-ref", "-q", "--short", &format!("refs/remotes/{remote}/HEAD")])
            .map(|text| text.trim().to_string());
        if let Some(head) = head.filter(|head| !head.is_empty() && commit_of(git, head).is_some()) {
            return Some(head);
        }
    }
    for name in FALLBACK_BASES {
        for remote in &ordered {
            if commit_of(git, &format!("refs/remotes/{remote}/{name}")).is_some() {
                return Some(format!("{remote}/{name}"));
            }
        }
        if commit_of(git, &format!("refs/heads/{name}")).is_some() {
            return Some(name.to_string());
        }
    }
    None
}

pub fn read_health(git: &Git, wanted_base: Option<&str>, now: i64) -> Result<HealthData, GitError> {
    let remotes = list_remotes(git);
    let base = detect_base(git, wanted_base, &remotes);
    // The hash goes into the format string, so a ref name with odd characters cannot break it.
    let tip = base.as_deref().and_then(|base| commit_of(git, base));
    let format = format!("--format={HEALTH_FORMAT}");
    let text = git.run(&["for-each-ref", &format, "refs/heads", "refs/remotes"])?;
    let merged: HashSet<String> = tip
        .as_deref()
        .and_then(|tip| {
            git.probe(&[
                "for-each-ref",
                &format!("--merged={tip}"),
                "--format=%(refname)",
                "refs/heads",
                "refs/remotes",
            ])
        })
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect();
    // Needs git 2.41; without it the list shows no counts.
    let counts = tip
        .as_deref()
        .and_then(|tip| {
            git.probe(&["for-each-ref", &format!("--format={}", counts_format(tip)), "refs/heads", "refs/remotes"])
        })
        .map(|text| parse_counts(&text));
    let base_name = base_name_of(base.as_deref(), &remotes);
    let input = HealthInput {
        remote_names: &remotes,
        merged: &merged,
        counts: counts.as_ref(),
        base_name: base_name.as_deref(),
        now,
    };
    Ok(HealthData { base, branches: parse_health(&text, &input) })
}

//! The reading for opening a pull request from a branch: which remote and repository it goes to, whether the branch is on the remote,
//! the branches of the remote to choose a base from, the last commit and the template of the description. It runs git, so off the
//! UI thread.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use atlas_core::text::tl;
use atlas_core::{Git, tlf};

use crate::pull_start::{MAX_TEMPLATE, TEMPLATE_PATHS, head_on_remote, target_remote};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFacts {
    pub remote: String,
    /// `owner/name` of the repository the remote names.
    pub repo: String,
    /// The branch as the remote knows it.
    pub head: String,
    /// Whether the remote has it already: a pull request needs that.
    pub pushed: bool,
    pub remote_branches: Vec<String>,
    pub subject: String,
    pub body: String,
    pub template: Option<String>,
}

/// (name, address) of each remote.
fn remotes(git: &Git) -> Vec<(String, String)> {
    let Some(text) = git.probe(&["config", "--get-regexp", "^remote\\..*\\.url$"]) else { return Vec::new() };
    text.lines()
        .filter_map(|line| {
            let (key, url) = line.split_once(' ')?;
            let name = key.strip_prefix("remote.")?.strip_suffix(".url")?;
            Some((name.to_string(), url.trim().to_string()))
        })
        .collect()
}

fn probed(git: &Git, args: &[&str]) -> Option<String> {
    git.probe(args).map(|text| text.trim().to_string()).filter(|text| !text.is_empty())
}

/// The first template that is a plain file of the repository: a link is not followed, so that a template cannot be made to show
/// a file from elsewhere, and a long one is not read.
fn read_template(root: &Path) -> Option<String> {
    TEMPLATE_PATHS.iter().find_map(|relative| {
        let path = root.join(relative);
        let meta = std::fs::symlink_metadata(&path).ok()?;
        if !meta.file_type().is_file() || meta.len() > MAX_TEMPLATE {
            return None;
        }
        let mut text = String::new();
        File::open(&path).ok()?.take(MAX_TEMPLATE).read_to_string(&mut text).ok()?;
        Some(text)
    })
}

/// `branch` is a local branch; `host` is where the signed-in account lives.
pub fn read_start_facts(git: &Git, root: &Path, branch: &str, host: &str) -> Result<StartFacts, String> {
    if branch.is_empty() || branch.starts_with('-') {
        return Err(tl("That is not a branch."));
    }
    let tracked_remote = probed(git, &["config", "--get", &format!("branch.{branch}.remote")]);
    let upstream =
        probed(git, &["rev-parse", "--abbrev-ref", "--symbolic-full-name", &format!("{branch}@{{upstream}}")]);
    let (remote, found) = target_remote(&remotes(git), tracked_remote.as_deref(), host)
        .ok_or_else(|| tlf!("This repository has no remote on {host}.", host = host))?;
    let head = head_on_remote(branch, upstream.as_deref(), &remote);
    let prefix = format!("refs/remotes/{remote}/");
    let listing = git.probe(&["for-each-ref", "--format=%(refname)", &prefix]).unwrap_or_default();
    let remote_branches: Vec<String> = listing
        .lines()
        .filter_map(|line| line.strip_prefix(prefix.as_str()))
        .filter(|name| *name != "HEAD")
        .map(str::to_string)
        .collect();
    let pushed = remote_branches.contains(&head);
    let last = |format: &str| {
        probed(git, &["log", "-1", &format!("--format={format}"), "--end-of-options", branch, "--"]).unwrap_or_default()
    };
    Ok(StartFacts {
        remote,
        repo: found.slug(),
        head,
        pushed,
        remote_branches,
        subject: last("%s"),
        body: last("%b"),
        template: read_template(root),
    })
}

/// How many commits `branch` has that `remote/base` lacks; 2 when that cannot be told (the base was never fetched), which is
/// "more than one" for the title and the description.
pub fn commits_ahead(git: &Git, remote: &str, base: &str, branch: &str) -> usize {
    probed(git, &["rev-list", "--count", &format!("{remote}/{base}..{branch}"), "--"])
        .and_then(|text| text.parse().ok())
        .unwrap_or(2)
}

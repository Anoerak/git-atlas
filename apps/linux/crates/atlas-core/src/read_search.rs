//! Port of read-search.swift: a search of the whole history, not only what the graph has loaded. An invalid regular expression is the
//! usual error; git says so on its first line.

use std::collections::HashMap;

use crate::avatar_key::avatar_key;
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::log_args::revision_args;
use crate::parse_log_body::{BODY_FORMAT, parse_log_with_body};
use crate::search_args::{build_match_args, build_search_args};
use crate::search_matches::{body_snippet, line_test, parse_name_matches, parse_patch_matches};
use crate::search_model::{
    CommitWithBody, SEARCH_LIMIT, SearchHit, SearchMatch, SearchMode, SearchQuery, SearchResult,
};

const MIN_PREFIX: usize = 4;
const MAX_CANDIDATES: usize = 50;

fn count_commits(git: &Git, query: &SearchQuery) -> usize {
    let revisions = revision_args(&query.scope);
    let mut args = vec!["rev-list", "--count"];
    args.extend(revisions.iter().map(String::as_str));
    args.push("--");
    git.probe(&args).and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// The files and lines that made each commit match; message and author searches need no second pass.
fn read_matches(git: &Git, query: &SearchQuery, commits: &[CommitWithBody]) -> HashMap<String, Vec<SearchMatch>> {
    if !matches!(query.mode, SearchMode::Content | SearchMode::File) || commits.is_empty() {
        return HashMap::new();
    }
    let hashes: Vec<String> = commits.iter().map(|commit| commit.record.hash.clone()).collect();
    let output = git.probe(&strs(&build_match_args(query, &hashes))).unwrap_or_default();
    if query.mode == SearchMode::File {
        return parse_name_matches(&output);
    }
    let test = line_test(query);
    parse_patch_matches(&output, test.as_deref())
}

fn reachable(git: &Git, hash: &str) -> bool {
    let contains = format!("--contains={hash}");
    let refs = git.probe(&[
        "for-each-ref",
        "--count=1",
        &contains,
        "--format=%(refname)",
        "refs/heads",
        "refs/remotes",
        "refs/tags",
    ]);
    refs.is_some_and(|text| !text.trim().is_empty())
        || git.probe(&["merge-base", "--is-ancestor", hash, "HEAD"]).is_some()
}

/// Commits whose hash starts with `prefix`, found through the object database instead of walking history.
pub fn find_by_hash_prefix(git: &Git, prefix: &str) -> Vec<CommitWithBody> {
    let text = prefix.trim().to_lowercase();
    if text.len() < MIN_PREFIX || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return vec![];
    }
    let disambiguate = format!("--disambiguate={text}");
    let objects: Vec<String> = git
        .probe(&["rev-parse", &disambiguate])
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .take(MAX_CANDIDATES)
        .map(String::from)
        .collect();
    if objects.is_empty() {
        return vec![];
    }
    let options = RunOptions { stdin: Some(format!("{}\n", objects.join("\n")).into_bytes()), ..RunOptions::default() };
    let Ok(types) = git.run_with(&["cat-file", "--batch-check=%(objectname) %(objecttype)"], options) else {
        return vec![];
    };
    let hashes: Vec<&str> =
        types.lines().filter(|line| line.ends_with(" commit")).filter_map(|line| line.split(' ').next()).collect();
    if hashes.is_empty() {
        return vec![];
    }
    let format = format!("--format={BODY_FORMAT}");
    let mut args = vec!["log", "--no-walk=unsorted", "-z", "--no-color", format.as_str()];
    args.extend(&hashes);
    args.push("--");
    let Ok(found) = git.run(&args) else { return vec![] };
    parse_log_with_body(&found).into_iter().filter(|commit| reachable(git, &commit.record.hash)).collect()
}

fn find_commits(git: &Git, query: &SearchQuery) -> Result<(Vec<CommitWithBody>, bool), GitError> {
    if query.mode == SearchMode::Hash {
        return Ok((find_by_hash_prefix(git, &query.text), false));
    }
    let mut all = parse_log_with_body(&git.run(&strs(&build_search_args(query, SEARCH_LIMIT)))?);
    let truncated = all.len() > SEARCH_LIMIT;
    all.truncate(SEARCH_LIMIT);
    Ok((all, truncated))
}

fn to_hit(commit: &CommitWithBody, query: &SearchQuery, found: Vec<SearchMatch>) -> SearchHit {
    SearchHit {
        hash: commit.record.hash.clone(),
        subject: commit.record.subject.clone(),
        author_name: commit.record.author_name.clone(),
        avatar: avatar_key(&commit.record.author_email),
        author_time: commit.record.author_time,
        snippet: body_snippet(commit, query),
        matches: found,
    }
}

pub fn read_search(git: &Git, query: &SearchQuery) -> SearchResult {
    if query.text.trim().is_empty() {
        return SearchResult::default();
    }
    let (scanned, found) = std::thread::scope(|scope| {
        let scanned = scope.spawn(|| count_commits(git, query));
        let found = find_commits(git, query);
        (scanned.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)), found)
    });
    match found {
        Ok((commits, truncated)) => {
            let mut matches = read_matches(git, query, &commits);
            let hits = commits
                .iter()
                .map(|commit| to_hit(commit, query, matches.remove(&commit.record.hash).unwrap_or_default()))
                .collect();
            SearchResult { hits, scanned, truncated, error: None }
        }
        Err(error) => {
            let message = error.message();
            let first = message.lines().next().unwrap_or(&message);
            SearchResult {
                error: Some(first.strip_prefix("fatal: ").unwrap_or(first).to_string()),
                ..SearchResult::default()
            }
        }
    }
}

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use atlas_core::text::tl;
use serde_json::json;

use crate::client::Client;
use crate::error::GitHubError;
use crate::json::Lenient;
use crate::pull_request::PullRequest;
use crate::pull_request_mapper::map_search_node;
use crate::repo_names::is_excluded;
use crate::search_queries::{SEARCH_DOCUMENT, SearchKind, SearchScope, build_search_jobs};

const CONCURRENCY: usize = 4;
const MAX_PAGES: usize = 10;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchScope {
    pub search: SearchScope,
    pub exclude_patterns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchResult {
    pub mine: Vec<PullRequest>,
    pub review: Vec<PullRequest>,
    pub warnings: Vec<String>,
    pub saml_blocked: bool,
}

#[derive(Default)]
struct Pages {
    prs: Vec<PullRequest>,
    warnings: Vec<String>,
    saml_blocked: bool,
}

fn search_all_pages(client: &Client, query: &str) -> Result<Pages, GitHubError> {
    let mut found = Pages::default();
    let mut after: Option<String> = None;
    for _ in 0..MAX_PAGES {
        let response = client.graphql(SEARCH_DOCUMENT, json!({"q": query, "after": after}))?;
        found.warnings.extend(response.warnings);
        found.saml_blocked |= response.saml_blocked;
        let search = &response.data["search"];
        if !search.is_object() {
            return Err(GitHubError::Api(tl("Unexpected response: missing search result")));
        }
        found.prs.extend(search["nodes"].items().iter().filter_map(map_search_node));
        let next =
            search["pageInfo"]["endCursor"].text().filter(|_| search["pageInfo"]["hasNextPage"].flag() == Some(true));
        match next {
            Some(cursor) => after = Some(cursor.to_string()),
            None => break,
        }
    }
    Ok(found)
}

/// Runs the jobs a few at a time, on threads, and keeps their order. The first failure stops the jobs not yet started.
pub fn map_concurrently<T: Sync, R: Send, E: Send>(
    items: &[T],
    limit: usize,
    work: impl Fn(&T) -> Result<R, E> + Sync,
) -> Result<Vec<R>, E> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let slots: Mutex<Vec<Option<Result<R, E>>>> = Mutex::new(items.iter().map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..limit.min(items.len()) {
            scope.spawn(|| {
                while !failed.load(Ordering::SeqCst) {
                    let index = next.fetch_add(1, Ordering::SeqCst);
                    let Some(item) = items.get(index) else { break };
                    let result = work(item);
                    if result.is_err() {
                        failed.store(true, Ordering::SeqCst);
                    }
                    slots.lock().unwrap()[index] = Some(result);
                }
            });
        }
    });
    let mut done = Vec::with_capacity(items.len());
    for slot in slots.into_inner().unwrap() {
        match slot {
            Some(Ok(value)) => done.push(value),
            Some(Err(error)) => return Err(error),
            None => {}
        }
    }
    Ok(done)
}

fn unique_by_url(prs: Vec<PullRequest>) -> Vec<PullRequest> {
    let mut seen = HashSet::new();
    prs.into_iter().filter(|pr| seen.insert(pr.url.clone())).collect()
}

pub fn fetch_pull_requests(client: &Client, scope: &FetchScope) -> Result<FetchResult, GitHubError> {
    let jobs = build_search_jobs(&scope.search);
    let results = map_concurrently(&jobs, CONCURRENCY, |job| search_all_pages(client, &job.query))?;
    let collect = |kind: SearchKind| -> Vec<PullRequest> {
        let all = jobs
            .iter()
            .zip(&results)
            .filter(|(job, _)| job.kind == kind)
            .flat_map(|(_, pages)| pages.prs.iter().cloned())
            .collect();
        unique_by_url(all).into_iter().filter(|pr| !is_excluded(&pr.repo, &scope.exclude_patterns)).collect()
    };
    let mut warnings: Vec<String> = Vec::new();
    for warning in results.iter().flat_map(|pages| &pages.warnings) {
        if !warnings.contains(warning) {
            warnings.push(warning.clone());
        }
    }
    Ok(FetchResult {
        mine: collect(SearchKind::Mine),
        review: collect(SearchKind::Review),
        warnings,
        saml_blocked: results.iter().any(|pages| pages.saml_blocked),
    })
}

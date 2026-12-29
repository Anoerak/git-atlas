mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use atlas_github::GitHubError;
use atlas_github::fetch_pull_requests::{FetchScope, fetch_pull_requests, map_concurrently};
use atlas_github::search_queries::SearchScope;
use atlas_github::{Request, Response, TransportError};
use serde_json::{Value, json};
use support::{Stub, client, ok};

fn node(number: i64, repo: &str) -> Value {
    json!({
        "__typename": "PullRequest", "number": number, "title": "t", "url": format!("https://github.com/{repo}/pull/{number}"),
        "updatedAt": "2026-12-15T10:00:00Z", "repository": {"nameWithOwner": repo}
    })
}

fn page(nodes: &[Value], next: Option<&str>) -> Result<Response, TransportError> {
    let info = next.map_or(
        json!({"hasNextPage": false, "endCursor": null}),
        |cursor| json!({"hasNextPage": true, "endCursor": cursor}),
    );
    ok(&json!({"data": {"search": {"pageInfo": info, "nodes": nodes}}}).to_string())
}

fn variables(request: &Request) -> (String, Option<String>) {
    let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).unwrap();
    (body["variables"]["q"].as_str().unwrap_or("").to_string(), body["variables"]["after"].as_str().map(str::to_string))
}

fn numbers(prs: &[atlas_github::pull_request::PullRequest]) -> Vec<i64> {
    prs.iter().map(|pr| pr.number).collect()
}

fn scope(repos: &[&str], orgs: &[&str]) -> FetchScope {
    FetchScope {
        search: SearchScope {
            repos: repos.iter().map(|s| s.to_string()).collect(),
            orgs: orgs.iter().map(|s| s.to_string()).collect(),
        },
        exclude_patterns: vec![],
    }
}

#[test]
fn pages_are_followed_and_duplicates_across_queries_dropped() {
    let stub = Stub::new(|request, _| {
        let (query, after) = variables(request);
        if !query.contains("author:@me") {
            return page(&[node(7, "acme/app")], None);
        }
        if after.is_none() {
            page(&[node(1, "acme/app"), node(2, "acme/app")], Some("c1"))
        } else {
            page(&[node(2, "acme/app"), node(3, "acme/app")], None)
        }
    });
    let result = fetch_pull_requests(&client(&stub), &scope(&["acme/app"], &[])).unwrap();
    assert_eq!(numbers(&result.mine), [1, 2, 3]);
    assert_eq!(numbers(&result.review), [7]);
    assert_eq!(stub.requests().len(), 3);
    let cursors: Vec<Option<String>> = stub.requests().iter().map(|r| variables(r).1).collect();
    assert_eq!(
        cursors.iter().filter(|c| c.as_deref() == Some("c1")).count(),
        1,
        "the cursor of the first page is sent once"
    );
}

#[test]
fn six_repositories_and_two_organisations_make_eight_queries() {
    let stub = Stub::new(|_, _| page(&[], None));
    let repos: Vec<String> = (1..=6).map(|n| format!("acme/r{n}")).collect();
    let repos: Vec<&str> = repos.iter().map(String::as_str).collect();
    fetch_pull_requests(&client(&stub), &scope(&repos, &["acme", "beta"])).unwrap();
    let queries: Vec<String> = stub.requests().iter().map(|r| variables(r).0).collect();
    assert_eq!(queries.len(), 8);
    assert!(
        queries.iter().any(|q| q.contains("repo:acme/r1 repo:acme/r2 repo:acme/r3 repo:acme/r4 repo:acme/r5")
            && q.contains("author:@me"))
    );
    assert!(queries.iter().any(|q| q.ends_with("repo:acme/r6") && q.contains("review-requested:@me")));
    assert!(queries.iter().any(|q| q.ends_with("org:beta archived:false")));
}

#[test]
fn excluded_repositories_are_dropped_and_problems_collected() {
    let body = json!({
        "data": {"search": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [node(1, "acme/keep"), node(2, "skip/me")]}},
        "errors": [{"message": "warning one"}, {"message": "Resource protected by organization SAML enforcement"}]
    })
    .to_string();
    let stub = Stub::new(move |_, _| ok(&body));
    let mut with_exclusion = scope(&[], &[]);
    with_exclusion.exclude_patterns = vec!["skip/*".into()];
    let result = fetch_pull_requests(&client(&stub), &with_exclusion).unwrap();
    assert_eq!(result.mine.iter().map(|pr| pr.repo.as_str()).collect::<Vec<_>>(), ["acme/keep"]);
    assert_eq!(
        result.warnings,
        ["warning one"],
        "the same warning from several queries is told once, and SAML is not a warning"
    );
    assert!(result.saml_blocked);
}

#[test]
fn a_missing_search_result_is_an_error() {
    let stub = Stub::new(|_, _| ok(r#"{"data":{"other":1}}"#));
    assert_eq!(
        fetch_pull_requests(&client(&stub), &scope(&[], &[])).unwrap_err(),
        GitHubError::Api("Unexpected response: missing search result".into())
    );
}

#[test]
fn a_failing_query_fails_the_fetch() {
    let stub = Stub::new(|request, _| {
        if variables(request).0.contains("review-requested") { Ok(Response::new(401, "{}")) } else { page(&[], None) }
    });
    assert_eq!(fetch_pull_requests(&client(&stub), &scope(&[], &[])).unwrap_err(), GitHubError::Rejected);
}

#[test]
fn the_search_stops_after_ten_pages() {
    let stub = Stub::new(|_, _| page(&[node(1, "acme/app")], Some("more")));
    let result = fetch_pull_requests(&client(&stub), &scope(&[], &[])).unwrap();
    assert_eq!(stub.requests().len(), 20, "ten pages for each of the two queries");
    assert_eq!(result.mine.len(), 1, "the same pull request on every page is one");
}

#[test]
fn queries_run_a_few_at_a_time_and_keep_their_order() {
    let running = AtomicUsize::new(0);
    let most = AtomicUsize::new(0);
    let numbers: Vec<u64> = (1..=9).collect();
    let results = map_concurrently(&numbers, 4, |value| -> Result<u64, ()> {
        let now = running.fetch_add(1, Ordering::SeqCst) + 1;
        most.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(1 + value * 7 % 15));
        running.fetch_sub(1, Ordering::SeqCst);
        Ok(value * 2)
    })
    .unwrap();
    assert_eq!(results, numbers.iter().map(|n| n * 2).collect::<Vec<_>>());
    let most = most.load(Ordering::SeqCst);
    assert!((2..=4).contains(&most), "at most four at a time, and more than one: {most}");
}

#[test]
fn the_first_failure_stops_the_jobs_not_yet_started() {
    let started = AtomicUsize::new(0);
    let items: Vec<usize> = (0..40).collect();
    let result = map_concurrently(&items, 2, |item| {
        started.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(5));
        if *item == 3 { Err("boom") } else { Ok(*item) }
    });
    assert_eq!(result, Err("boom"));
    assert!(started.load(Ordering::SeqCst) < 40, "the rest were not started");
    assert_eq!(map_concurrently::<u8, u8, ()>(&[], 4, |_| Ok(0)), Ok(vec![]));
}

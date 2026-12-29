use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use atlas_core::graph_model::{GraphData, GraphRow, RowLane};
use atlas_core::operation::OperationKind;
use atlas_core::rebase_progress::{RebaseProgress, RebaseReason};
use atlas_core::status::{ChangeStatus, FileChange, ParsedStatus};
use atlas_github::activity::ALL_KINDS;
use atlas_github::feed::{Feed, VERSION};
use atlas_github::feed_build::{FeedInput, RepoInput, make_feed};
use atlas_github::feed_write::write_feed;
use atlas_github::notification::Notification;
use atlas_github::pull_request::{CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState};
use atlas_github::sections::group_pull_requests;
use atlas_github::time::{format_timestamp, parse_timestamp_ms};

// The fixtures of snapshot-tests.swift, so that the same inputs are expected to give the same numbers.
const NOW: &str = "2026-12-16T00:00:00Z";

fn now() -> i64 {
    parse_timestamp_ms(NOW).unwrap()
}

fn pr(
    number: i64,
    repo: &str,
    branch: &str,
    checks: ChecksState,
    review: ReviewState,
    counts: Option<CheckCounts>,
) -> PullRequest {
    PullRequest {
        number,
        title: format!("Title {number}"),
        url: format!("https://github.com/{repo}/pull/{number}"),
        repo: repo.into(),
        is_draft: false,
        created_at: "2026-12-15T10:00:00Z".into(),
        updated_at: "2026-12-15T11:00:00Z".into(),
        author: "devon".into(),
        author_is_bot: false,
        branch: branch.into(),
        is_cross_repository: false,
        labels: vec![],
        mergeable: MergeableState::Mergeable,
        checks,
        check_counts: counts,
        review,
        has_pending_review_requests: false,
        author_avatar: None,
    }
}

fn plain(number: i64, repo: &str) -> PullRequest {
    pr(number, repo, "feature/x", ChecksState::Success, ReviewState::None, None)
}

fn thread(id: &str, reason: &str, unread: bool, at: &str) -> Notification {
    Notification {
        id: id.into(),
        unread,
        reason: reason.into(),
        updated_at: at.into(),
        title: format!("Thread {id}"),
        subject_type: "PullRequest".into(),
        repo: "o/harbor-api".into(),
        web_url: format!("https://github.com/o/harbor-api/pull/{id}"),
        number: None,
    }
}

fn input<'a>(
    signed_in: bool,
    sections: Option<&'a atlas_github::sections::SectionMap>,
    inbox: &'a [Notification],
    repos: &'a [RepoInput<'a>],
) -> FeedInput<'a> {
    FeedInput {
        running: true,
        signed_in,
        login: signed_in.then_some("mira"),
        sections,
        inbox,
        repos,
        held: &[],
        kinds: &ALL_KINDS,
        now_ms: now(),
    }
}

fn row(hash: &str, subject: &str) -> GraphRow {
    GraphRow {
        hash: hash.into(),
        parents: vec![],
        subject: subject.into(),
        author_name: "Tester".into(),
        avatar: String::new(),
        author_time: 0,
        badges: vec![],
        lane: RowLane { column: 0, color: 0, merge: false, segments: vec![] },
        wip: None,
    }
}

fn change(path: &str, status: ChangeStatus) -> FileChange {
    FileChange { path: path.into(), old_path: None, status, additions: None, deletions: None }
}

#[test]
fn signed_out_is_empty_but_keeps_the_repositories() {
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: None, failure: None }];
    let feed = make_feed(&input(false, None, &[], &repos));
    assert!(!feed.signed_in && feed.pulls.is_empty() && feed.needs.total == 0 && feed.login.is_none());
    assert_eq!(feed.repos.iter().map(|repo| repo.name.as_str()).collect::<Vec<_>>(), ["r"]);
    assert_eq!(feed.generated_at, NOW);
}

#[test]
fn the_numbers_and_rows_come_from_the_sections_and_the_inbox() {
    let counts = CheckCounts { passed: 2, failed: 0, pending: 3 };
    let mine = [
        pr(421, "o/harbor-api", "feature/x", ChecksState::Pending, ReviewState::None, Some(counts)),
        pr(88, "o/pixel-forge", "feature/x", ChecksState::Failure, ReviewState::ChangesRequested, None),
    ];
    let review = [plain(231, "o/copper-ui"), plain(229, "o/copper-ui")];
    let sections = group_pull_requests(&mine, &review, 30, false, now());
    let inbox = [
        thread("1", "review_requested", true, "2026-12-15T11:00:00Z"),
        thread("2", "ci_activity", true, "2026-12-15T12:00:00Z"),
        thread("3", "mention", false, "2026-12-15T11:00:00Z"),
    ];
    let feed = make_feed(&input(true, Some(&sections), &inbox, &[]));
    assert_eq!((feed.needs.reviews, feed.needs.failing, feed.needs.changes_requested), (2, 1, 1));
    // Two review requests, my pull request 88 that needs me, and the two unread threads that are about neither.
    assert_eq!(feed.needs.total, 5);
    assert!(feed.pulls.iter().take(2).all(|pull| pull.section == "review"));
    assert!(feed.pulls.iter().any(|pull| pull.number == 421 && pull.section == "mine"));
    assert_eq!((feed.inbox.unread, feed.inbox.review_requested, feed.inbox.ci_failures), (2, 1, 1));
    assert_eq!(feed.threads.iter().map(|thread| thread.id.as_str()).collect::<Vec<_>>(), ["2", "1"]);
    assert_eq!(feed.login.as_deref(), Some("mira"));
}

#[test]
fn the_lists_are_capped() {
    let many: Vec<_> = (1..=20).map(|number| plain(number, "o/harbor-api")).collect();
    let inbox: Vec<_> =
        (1..=20).map(|number| thread(&number.to_string(), "mention", true, "2026-12-15T11:00:00Z")).collect();
    let sections = group_pull_requests(&[], &many, 30, false, now());
    let feed = make_feed(&input(true, Some(&sections), &inbox, &[]));
    assert_eq!((feed.pulls.len(), feed.threads.len()), (8, 6));
    assert_eq!(feed.inbox.unread, 20, "the count is of all of them, the list is capped");
}

#[test]
fn a_repository_carries_its_branch_head_and_linked_pull_request() {
    let counts = CheckCounts { passed: 1, failed: 0, pending: 1 };
    let mine = [pr(7, "o/work", "feature/x", ChecksState::Pending, ReviewState::Approved, Some(counts))];
    let sections = group_pull_requests(&mine, &[], 30, false, now());
    let graph = GraphData {
        rows: vec![row("wip", "Uncommitted changes"), row("bbb", "second"), row("aaa", "first")],
        lane_count: 1,
        has_more: false,
        head_hash: Some("aaa".into()),
        head_name: Some("feature/x".into()),
    };
    let status = ParsedStatus {
        branch: Some("feature/x".into()),
        ahead: 2,
        behind: 1,
        staged: vec![change("a.txt", ChangeStatus::M)],
        changed: vec![change("b.txt", ChangeStatus::M), change("c.txt", ChangeStatus::D)],
        untracked: vec![change("d.txt", ChangeStatus::U)],
        fetched_at: Some(1_800_000_000_000),
        ..ParsedStatus::default()
    };
    let repos =
        [RepoInput { name: "work", path: "/home/u/work", graph: Some(&graph), status: Some(&status), failure: None }];
    let feed = make_feed(&input(true, Some(&sections), &[], &repos));
    let repo = &feed.repos[0];
    assert_eq!(repo.branch.as_deref(), Some("feature/x"));
    assert_eq!((repo.ahead, repo.behind, repo.changes, repo.staged), (2, 1, 4, 1));
    assert_eq!(
        (repo.head_hash.as_deref(), repo.head_subject.as_deref()),
        (Some("aaa"), Some("first")),
        "the head, not the uncommitted row"
    );
    assert_eq!((repo.pr_number, repo.pr_checks, repo.pr_review), (Some(7), Some(counts), Some(ReviewState::Approved)));
    assert_eq!(repo.fetched_at, Some(1_800_000_000_000));
    assert_eq!(repo.operation, None);

    // Another repository of the same pull request's slug but a different folder name is not linked to it.
    let other = [RepoInput { name: "elsewhere", path: "/e", graph: None, status: Some(&status), failure: None }];
    assert_eq!(make_feed(&input(true, Some(&sections), &[], &other)).repos[0].pr_number, None);
}

#[test]
fn a_stopped_rebase_keeps_its_branch_and_conflicts() {
    let status = ParsedStatus {
        branch: None,
        operation: Some(OperationKind::Rebase),
        rebase: Some(RebaseProgress {
            step: 1,
            total: 3,
            branch: Some("other".into()),
            onto: "main".into(),
            stopped_hash: None,
            stopped_subject: "a commit".into(),
            reason: RebaseReason::Conflict,
            autostash: false,
        }),
        conflicted: vec![change("c.txt", ChangeStatus::X)],
        ..ParsedStatus::default()
    };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&status), failure: None }];
    let feed = make_feed(&input(false, None, &[], &repos));
    let repo = &feed.repos[0];
    assert_eq!(
        (repo.operation, repo.branch.as_deref(), repo.step, repo.total),
        (Some("rebase"), Some("other"), Some(1), Some(3))
    );
    assert_eq!(repo.conflicts, ["c.txt"]);
    assert_eq!(repo.changes, 1, "a conflicted file is a change");
}

fn sample() -> Feed {
    let mine = [pr(88, "o/pixel-forge", "work", ChecksState::Failure, ReviewState::None, None)];
    let sections = group_pull_requests(&mine, &[], 30, false, now());
    let inbox = [thread("1", "mention", true, "2026-12-15T11:00:00Z")];
    let status = ParsedStatus { branch: Some("main".into()), ..ParsedStatus::default() };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&status), failure: None }];
    make_feed(&input(true, Some(&sections), &inbox, &repos))
}

#[test]
fn the_text_is_sorted_versioned_and_holds_no_secret() {
    let text = sample().encode();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    assert_eq!(
        keys,
        [
            "activities",
            "generatedAt",
            "inbox",
            "login",
            "needs",
            "pulls",
            "repos",
            "running",
            "signedIn",
            "threads",
            "version",
            "widget"
        ]
    );
    assert_eq!(value["version"], VERSION);
    assert_eq!(value["widget"], true, "the widgets show unless the app says to hide them");
    assert_eq!(value["pulls"][0]["checks"], "failure");
    assert_eq!(value["needs"]["changesRequested"], 0);
    assert!(!text.to_lowercase().contains("token"), "nothing of the sign-in is in the file");

    // A value that is absent has no key: a repository with no pull request and no operation says nothing about them.
    let repo = value["repos"][0].as_object().unwrap();
    assert!(
        ["prNumber", "prChecks", "prReview", "operation", "step", "total", "fetchedAt", "headHash"]
            .iter()
            .all(|key| !repo.contains_key(*key))
    );
    assert_eq!(repo["conflicts"], serde_json::json!([]));

    let out = make_feed(&input(false, None, &[], &[])).to_json();
    assert!(out.get("login").is_none());
}

#[test]
fn the_same_content_is_not_worth_a_write_and_a_change_is() {
    let first = sample();
    let mut later = first.clone();
    later.generated_at = format_timestamp(now() + 60_000);
    assert!(first.same_content(&later));
    later.needs.total += 1;
    assert!(!first.same_content(&later));
    let mut quitting = first.clone();
    quitting.running = false;
    assert!(!first.same_content(&quitting), "the last write of a quitting app is a change");
}

#[test]
fn a_timestamp_is_written_in_the_form_it_is_read() {
    assert_eq!(format_timestamp(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_timestamp(1_000_999), "1970-01-01T00:16:40Z");
    for text in [
        "2026-12-16T09:00:00Z",
        "2028-02-29T23:59:59Z",
        "1999-12-31T23:59:59Z",
        "2100-03-01T00:00:00Z",
        "2000-02-29T12:00:00Z",
    ] {
        assert_eq!(format_timestamp(parse_timestamp_ms(text).unwrap()), text);
    }
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("atlas-feed-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder
}

#[test]
fn the_file_is_made_with_its_folder_replaced_whole_and_private() {
    let folder = folder("write");
    let path = folder.join("state").join("feed.json");
    write_feed(&path, "one").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "one");
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    write_feed(&path, "two").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "two");
    let left: Vec<_> = fs::read_dir(path.parent().unwrap()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(left, ["feed.json"], "no temporary file is left behind");
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_write_that_cannot_be_made_leaves_the_old_file_and_no_temporary_one() {
    let folder = folder("refused");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("feed.json");
    write_feed(&path, "kept").unwrap();
    // The target is a directory, so the rename is refused.
    let blocked = folder.join("blocked");
    fs::create_dir_all(blocked.join("inner")).unwrap();
    assert!(write_feed(&blocked, "x").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "kept");
    let mut left: Vec<_> =
        fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["blocked", "feed.json"]);
    let _ = fs::remove_dir_all(&folder);
}

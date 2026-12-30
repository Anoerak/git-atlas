//! What the feed says of the live activities, the changed files and the latest commits.

use atlas_core::badges::{BadgeKind, RefBadge};
use atlas_core::graph_model::{GraphData, GraphRow, RowLane};
use atlas_core::operation::OperationKind;
use atlas_core::status::{ChangeStatus, FileChange, ParsedStatus};
use atlas_github::activity::{ALL_KINDS, Activity, Body, Kind, PullBody, Tint};
use atlas_github::feed_build::{FeedInput, RepoInput, make_feed};
use atlas_github::pull_request::{CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState};
use atlas_github::sections::group_pull_requests;
use atlas_github::time::parse_timestamp_ms;

const NOW: &str = "2026-12-16T00:00:00Z";

fn now() -> i64 {
    parse_timestamp_ms(NOW).unwrap()
}

fn mine(number: i64, checks: ChecksState, counts: Option<CheckCounts>) -> PullRequest {
    PullRequest {
        number,
        title: format!("Title {number}"),
        url: format!("https://github.com/o/r/pull/{number}"),
        repo: "o/r".into(),
        is_draft: false,
        created_at: "2026-12-15T10:00:00Z".into(),
        updated_at: "2026-12-15T11:00:00Z".into(),
        author: "mira".into(),
        author_is_bot: false,
        branch: format!("b{number}"),
        is_cross_repository: false,
        labels: vec![],
        mergeable: MergeableState::Mergeable,
        checks,
        check_counts: counts,
        review: ReviewState::None,
        has_pending_review_requests: false,
        author_avatar: None,
    }
}

fn file(path: &str, status: ChangeStatus) -> FileChange {
    FileChange { path: path.into(), old_path: None, status, additions: Some(3), deletions: Some(1) }
}

fn row(hash: &str, subject: &str, time: i64) -> GraphRow {
    GraphRow {
        hash: hash.into(),
        parents: vec![],
        subject: subject.into(),
        author_name: "Tester".into(),
        avatar: String::new(),
        author_time: time,
        badges: vec![],
        lane: RowLane { column: 1, color: 2, merge: true, segments: vec![] },
        wip: None,
    }
}

fn toast(id: &str, until_ms: Option<i64>) -> Activity {
    Activity {
        id: id.into(),
        kind: Kind::Merged,
        repo_name: "r".into(),
        repo_path: None,
        title: "Merged".into(),
        subtitle: "#1 into main".into(),
        icon: "merged",
        count: None,
        tint: Tint::Success,
        urgency: 20,
        lasts: Some(6),
        until_ms,
        body: Body::Pull(PullBody {
            number: 1,
            title: "t".into(),
            repo: "o/r".into(),
            url: "u".into(),
            author: None,
            branch: None,
        }),
    }
}

fn feed_with(
    repos: &[RepoInput],
    sections: Option<&atlas_github::sections::SectionMap>,
    held: &[Activity],
    kinds: &[Kind],
) -> atlas_github::feed::Feed {
    make_feed(&FeedInput {
        running: true,
        signed_in: true,
        login: Some("mira"),
        sections,
        inbox: &[],
        repos,
        held,
        kinds,
        now_ms: now(),
    })
}

#[test]
fn the_changed_files_come_in_the_order_of_the_changes_list_with_a_cap() {
    let status = ParsedStatus {
        branch: Some("main".into()),
        staged: vec![file("s.rs", ChangeStatus::A)],
        changed: vec![file("c.rs", ChangeStatus::M)],
        untracked: vec![file("u.rs", ChangeStatus::A)],
        conflicted: vec![file("x.rs", ChangeStatus::U)],
        ..ParsedStatus::default()
    };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&status), failure: None }];
    let files = &feed_with(&repos, None, &[], &ALL_KINDS).repos[0].files;
    let seen: Vec<_> = files.iter().map(|f| (f.path.as_str(), f.group, f.status)).collect();
    assert_eq!(
        seen,
        [("x.rs", "conflicted", 'U'), ("s.rs", "staged", 'A'), ("c.rs", "changed", 'M'), ("u.rs", "untracked", '?')]
    );
    assert_eq!((files[2].additions, files[2].deletions), (Some(3), Some(1)));

    let many = ParsedStatus {
        changed: (0..90).map(|n| file(&format!("f{n}.rs"), ChangeStatus::M)).collect(),
        ..ParsedStatus::default()
    };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&many), failure: None }];
    let repo = &feed_with(&repos, None, &[], &ALL_KINDS).repos[0];
    assert_eq!((repo.files.len(), repo.changes), (40, 90), "the list is capped, the count is not");
}

#[test]
fn the_latest_commits_carry_their_subject_refs_and_dot() {
    let mut first = row("aaa", "Latest", 1_700_000_000);
    first.badges = (0..6)
        .map(|n| RefBadge { label: format!("ref{n}"), kind: BadgeKind::Local, both: false, remote: None })
        .collect();
    let mut rows = vec![first];
    rows.extend((0..60).map(|n| row(&format!("h{n}"), &format!("Commit {n}"), 0)));
    rows.push(row("wip", "Uncommitted", 0));
    let graph = GraphData {
        rows,
        lane_count: 2,
        has_more: true,
        head_hash: Some("aaa".into()),
        head_name: Some("main".into()),
    };
    let repos = [RepoInput { name: "r", path: "/r", graph: Some(&graph), status: None, failure: None }];
    let commits = &feed_with(&repos, None, &[], &ALL_KINDS).repos[0].commits;
    assert_eq!(commits.len(), 30);
    assert_eq!(
        (commits[0].hash.as_str(), commits[0].subject.as_str(), commits[0].author.as_str(), commits[0].time),
        ("aaa", "Latest", "Tester", 1_700_000_000)
    );
    assert_eq!(commits[0].refs, ["ref0", "ref1", "ref2", "ref3"]);
    assert_eq!((commits[0].column, commits[0].color, commits[0].merge), (1, 2, true));
}

#[test]
fn a_stopped_operation_and_running_checks_are_activities_made_from_the_state() {
    let status = ParsedStatus {
        branch: Some("main".into()),
        operation: Some(OperationKind::Merge),
        conflicted: vec![file("x.rs", ChangeStatus::U)],
        ..ParsedStatus::default()
    };
    let repos = [RepoInput { name: "harbor", path: "/h", graph: None, status: Some(&status), failure: None }];
    let pulls = [
        mine(7, ChecksState::Pending, Some(CheckCounts { passed: 1, failed: 0, pending: 2 })),
        mine(8, ChecksState::Success, None),
    ];
    let sections = group_pull_requests(&pulls, &[], 30, false, now());
    let feed = feed_with(&repos, Some(&sections), &[], &ALL_KINDS);
    let seen: Vec<_> = feed.activities.iter().map(|a| (a.kind, a.title.as_str(), a.count.as_deref())).collect();
    assert_eq!(seen, [(Kind::Operation, "Merge stopped", Some("1")), (Kind::Checks, "Checks running", Some("1/3"))]);
    let json = feed.to_json();
    assert_eq!(json["activities"][0]["kind"], "operation");
    assert_eq!(json["activities"][0]["body"]["files"], serde_json::json!(["x.rs"]));
    assert_eq!(json["activities"][1]["body"]["number"], 7);
    assert!(json["activities"][1].get("until").is_none());
}

#[test]
fn a_toast_goes_when_it_has_ended_and_the_unwanted_kinds_never_come() {
    let held =
        [toast("merged:a", Some(now() + 1_000)), toast("merged:b", Some(now() - 1)), toast("merged:c", Some(now()))];
    let feed = feed_with(&[], None, &held, &ALL_KINDS);
    assert_eq!(feed.activities.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["merged:a"]);
    assert_eq!(feed_with(&[], None, &held, &ALL_KINDS).to_json()["activities"][0]["until"], now() + 1_000);
    assert!(feed_with(&[], None, &held, &[Kind::Operation]).activities.is_empty());
    assert!(feed_with(&[], None, &held, &[]).activities.is_empty());
}

#[test]
fn the_most_urgent_comes_first_and_there_are_at_most_eight() {
    let held: Vec<_> = (0..12).map(|n| toast(&format!("merged:{n:02}"), None)).collect();
    let status = ParsedStatus { operation: Some(OperationKind::Rebase), ..ParsedStatus::default() };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&status), failure: None }];
    let feed = feed_with(&repos, None, &held, &ALL_KINDS);
    assert_eq!(feed.activities.len(), 8);
    assert_eq!(feed.activities[0].kind, Kind::Operation);
    assert_eq!(feed.activities[1].id, "merged:00");
}

#[test]
fn signed_out_keeps_the_operations_of_the_repositories() {
    let status = ParsedStatus { operation: Some(OperationKind::Merge), ..ParsedStatus::default() };
    let repos = [RepoInput { name: "r", path: "/r", graph: None, status: Some(&status), failure: None }];
    let feed = make_feed(&FeedInput {
        running: true,
        signed_in: false,
        login: None,
        sections: None,
        inbox: &[],
        repos: &repos,
        held: &[],
        kinds: &ALL_KINDS,
        now_ms: now(),
    });
    assert_eq!(feed.activities.len(), 1);
    assert!(feed.pulls.is_empty());
}

#[test]
fn checks_that_all_passed_show_as_a_tick_for_five_seconds_and_lead_the_running_ones() {
    use atlas_github::activity_build::checks_passed_activity;
    let passed = mine(7, ChecksState::Success, Some(CheckCounts { passed: 4, failed: 0, pending: 0 }));
    let toast = checks_passed_activity(&passed);
    assert_eq!((toast.kind, toast.tint, toast.lasts, toast.icon), (Kind::Checks, Tint::Success, Some(5), "passed"));
    assert_eq!((toast.title.as_str(), toast.count.as_deref()), ("Checks passed", Some("4/4")));
    assert_eq!(toast.until_ms, None, "it only has a time once it is held");

    let held = [toast.expiring(now())];
    let running = mine(8, ChecksState::Pending, Some(CheckCounts { passed: 1, failed: 0, pending: 2 }));
    let sections = group_pull_requests(&[running], &[], 30, false, now());
    let feed = feed_with(&[], Some(&sections), &held, &ALL_KINDS);
    let json = feed.to_json();
    assert_eq!(json["activities"][0]["title"], "Checks passed", "above the checks that are still running");
    assert_eq!(json["activities"][0]["until"], now() + 5_000);
    assert_eq!(json["activities"][1]["title"], "Checks running");

    let later = make_feed(&FeedInput {
        running: true,
        signed_in: true,
        login: Some("mira"),
        sections: None,
        inbox: &[],
        repos: &[],
        held: &held,
        kinds: &ALL_KINDS,
        now_ms: now() + 5_000,
    });
    assert!(later.activities.is_empty(), "gone after the five seconds");
    assert!(
        feed_with(&[], None, &held, &[Kind::Push]).activities.is_empty(),
        "hidden when the Checks kind is switched off"
    );
}

#[test]
fn a_run_without_counts_has_no_count_on_its_tick() {
    use atlas_github::activity_build::checks_passed_activity;
    assert_eq!(checks_passed_activity(&mine(9, ChecksState::Success, None)).count, None);
    assert_eq!(
        checks_passed_activity(&mine(9, ChecksState::Success, Some(CheckCounts { passed: 0, failed: 0, pending: 0 })))
            .count,
        None
    );
}

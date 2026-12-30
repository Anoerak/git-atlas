mod support;

use atlas_core::rebase_progress::RebaseReason;
use atlas_core::{BranchFilter, CancelToken, Failure, GraphFilter, read_graph, read_refs, read_snapshot};
use support::{Repo, busy, conflict, parity, rebase_stop, wide};

fn filters() -> Vec<(&'static str, GraphFilter, usize)> {
    vec![
        ("default", GraphFilter::default(), 100),
        ("limit 4", GraphFilter::default(), 4),
        ("first parent", GraphFilter { first_parent: true, ..GraphFilter::default() }, 100),
        ("nothing extra", GraphFilter { remotes: false, tags: false, stashes: false, ..GraphFilter::default() }, 100),
        (
            "feature only",
            GraphFilter { branches: BranchFilter::Only(vec!["feature".into()]), ..GraphFilter::default() },
            100,
        ),
    ]
}

fn check(repo: &Repo, filter: &GraphFilter, limit: usize, label: &str) {
    let git = repo.git();
    // The snapshot's graph, refs and status (with line counts) are what the extension's three readers give.
    let snapshot = read_snapshot(&git, filter, limit).unwrap();
    assert_eq!(snapshot.graph, read_graph(&git, filter, limit).unwrap(), "{label}: the snapshot's graph");
    assert_eq!(snapshot.refs, read_refs(&git).unwrap(), "{label}: the snapshot's refs");
    parity::same_as_extension(&repo.path, filter, limit, &snapshot.graph, &snapshot.status, &snapshot.refs, label);
}

#[test]
fn the_busy_repository_reads_as_the_log_and_refs_say() {
    let repo = busy();
    let graph = read_graph(&repo.git(), &GraphFilter::default(), 100).unwrap();
    assert_eq!(graph.head_name.as_deref(), Some("main"));
    assert!(!graph.has_more);
    let wip = graph.rows[0].wip.expect("the dirty tree gives an uncommitted row first");
    assert_eq!((wip.staged, wip.changed, wip.untracked), (2, 1, 1));
    // Newest first: the uncommitted row, then the last commit with the branch badge.
    assert_eq!(graph.rows[1].subject, "after the stash");
    assert_eq!(graph.rows[1].badges[0].label, "main");
    assert!(graph.rows.iter().any(|row| row.lane.merge && row.subject == "Merge feature"));
    assert!(graph.rows.iter().flat_map(|row| &row.badges).any(|badge| badge.label == "stash@{0}"));
    assert!(graph.rows.iter().all(|row| row.avatar.len() == 64 || row.wip.is_some()));
}

#[test]
fn a_page_smaller_than_the_history_says_there_is_more() {
    let repo = busy();
    let graph = read_graph(&repo.git(), &GraphFilter::default(), 4).unwrap();
    assert!(graph.has_more);
    assert_eq!(graph.rows.len(), 5);
}

#[test]
fn an_unborn_repository_has_no_rows_until_something_is_in_the_tree() {
    let repo = Repo::new();
    let git = repo.git();
    assert!(read_graph(&git, &GraphFilter::default(), 100).unwrap().rows.is_empty());
    repo.write("x.txt", "x\n");
    let graph = read_graph(&git, &GraphFilter::default(), 100).unwrap();
    assert_eq!(graph.rows.len(), 1);
    assert_eq!(graph.rows[0].wip.map(|w| w.untracked), Some(1));
    assert_eq!(graph.head_name.as_deref(), Some("main"));
}

#[test]
fn a_cancelled_read_is_an_error_not_an_empty_graph() {
    let repo = busy();
    let token = CancelToken::new();
    token.cancel();
    let error = read_graph(&repo.git().with_cancel(token), &GraphFilter::default(), 100).unwrap_err();
    assert_eq!(error.failure, Failure::Cancelled);
}

#[test]
fn the_busy_repository_equals_the_extension_under_every_filter() {
    if !parity::available() {
        return;
    }
    let repo = busy();
    for (label, filter, limit) in filters() {
        check(&repo, &filter, limit, label);
    }
}

#[test]
fn a_repository_stopped_in_an_operation_equals_the_extension() {
    if !parity::available() {
        return;
    }
    for kind in ["merge", "rebase", "cherry-pick", "revert"] {
        check(&conflict(kind), &GraphFilter::default(), 100, kind);
    }
}

#[test]
fn a_rebase_stopped_for_each_reason_equals_the_extension() {
    if !parity::available() {
        return;
    }
    for how in ["conflict", "apply", "autostash", "edit", "exec"] {
        let repo = rebase_stop(how);
        let status = read_snapshot(&repo.git(), &GraphFilter::default(), 100).unwrap().status;
        let progress = status.rebase.as_ref().unwrap_or_else(|| panic!("{how}: no rebase progress"));
        let expected = match how {
            "conflict" | "apply" | "autostash" => RebaseReason::Conflict,
            "edit" => RebaseReason::Edit,
            _ => RebaseReason::Failed,
        };
        assert_eq!(progress.reason, expected, "{how}");
        assert_eq!(progress.autostash, how == "autostash", "{how}");
        check(&repo, &GraphFilter::default(), 100, &format!("rebase {how}"));
    }
}

#[test]
fn an_unborn_repository_and_a_detached_head_equal_the_extension() {
    if !parity::available() {
        return;
    }
    let unborn = Repo::new();
    unborn.write("x.txt", "x\n");
    check(&unborn, &GraphFilter::default(), 100, "unborn");
    let detached = Repo::new();
    detached.commit("first");
    detached.commit("second");
    detached.sh(&["checkout", "-q", "--detach", "HEAD~1"]);
    check(&detached, &GraphFilter::default(), 100, "detached");
}

#[test]
fn more_open_lanes_than_colours_and_an_octopus_merge_equal_the_extension() {
    if !parity::available() {
        return;
    }
    let repo = wide();
    let graph = read_graph(&repo.git(), &GraphFilter::default(), 100).unwrap();
    assert!(graph.lane_count >= 8, "the fixture must open more lanes than the palette has colours");
    assert!(graph.rows.iter().any(|row| row.parents.len() == 4), "the octopus merge");
    for (label, filter, limit) in filters() {
        check(&repo, &filter, limit, &format!("wide {label}"));
    }
}

mod support;

use atlas_core::reflog::{ReflogKind, UndoMode, plan_undo, read_entries, read_reflog};
use atlas_core::reflog_actions::{apply_undo, plan_restore, restore};
use atlas_core::{ActionError, Git};
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn head(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
}

fn reflog_text(repo: &Repo) -> String {
    repo.sh(&["reflog", "show", "--date=unix", "--format=%H%x1f%gd%x1f%gs", "--max-count=200", "HEAD", "--"])
        .trim_end()
        .to_string()
}

/// A history with every kind of move the reflog tells apart, ending on `clash` after a rebase that was aborted.
fn varied() -> Repo {
    let repo = Repo::new();
    repo.commit_file("one", "a.txt", "one\n");
    repo.commit_file("two", "b.txt", "two\n");
    repo.sh(&["commit", "-q", "--amend", "--allow-empty", "-m", "two amended"]);
    repo.sh(&["checkout", "-q", "-b", "feat"]);
    repo.commit("feat one");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit("three");
    repo.sh(&["merge", "-q", "--no-ff", "-m", "Merge feat", "feat"]);
    repo.sh(&["checkout", "-q", "-b", "topic", "HEAD~2"]);
    repo.commit("topic fix");
    repo.sh(&["checkout", "-q", "main"]);
    repo.sh(&["cherry-pick", "topic"]);
    repo.sh(&["revert", "--no-edit", "HEAD"]);
    repo.sh(&["reset", "-q", "--hard", "HEAD~1"]);
    repo.sh(&["checkout", "-q", "feat"]);
    repo.sh(&["rebase", "-q", "main"]);
    repo.sh(&["checkout", "-q", "--detach", "HEAD~1"]);
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("conflict on main", "a.txt", "main side\n");
    repo.sh(&["checkout", "-q", "-b", "clash", "HEAD~1"]);
    repo.commit_file("conflict on clash", "a.txt", "clash side\n");
    repo.attempt(&["rebase", "main"]);
    repo.sh(&["rebase", "--abort"]);
    repo
}

#[test]
fn every_point_of_a_varied_history_reads_and_plans_like_the_extension() {
    if !support::reflog_parity::available() {
        return;
    }
    let repo = varied();
    let text = reflog_text(&repo);
    assert!(text.lines().count() > 20);
    support::reflog_parity::same_reflog(&text, Some("clash"), "clash");
    support::reflog_parity::same_reflog(&text, None, "detached");
}

#[test]
fn pulls_with_a_rebase_and_odd_subjects_read_like_the_extension() {
    if !support::reflog_parity::available() {
        return;
    }
    let line = |n: u32, subject: &str| format!("{:040x}\u{1f}HEAD@{{{}}}\u{1f}{subject}", n, 1_700_000_000 + n * 60);
    let subjects = [
        "pull --rebase (finish): returning to refs/heads/main",
        "pull --rebase (pick): 3f2a1b subject of a commit",
        "pull --rebase (start): checkout 5f2a1b",
        "checkout: moving from main to 5f2a1b5f2a1b5f2a1b5f2a1b5f2a1b5f2a1b5f2a",
        "pull: Fast-forward",
        "pull origin main: Merge made by the 'ort' strategy.",
        "rebase (continue): updating HEAD",
        "rebase: no parenthesis here",
        "commit (merge): Merge branch 'x'",
        "merge feat: Fast-forward",
        "reset: moving to HEAD~1",
        "branch: Created from HEAD",
        "commit (initial): first",
    ];
    let text = subjects
        .iter()
        .enumerate()
        .map(|(n, subject)| line((subjects.len() - n) as u32, subject))
        .collect::<Vec<_>>()
        .join("\n");
    support::reflog_parity::same_reflog(&text, Some("main"), "pulls-attached");
    support::reflog_parity::same_reflog(&text, None, "pulls-detached");
}

#[test]
fn the_history_has_every_kind_the_planner_has_a_rule_for() {
    let data = read_reflog(&varied().git());
    for kind in [
        ReflogKind::Commit,
        ReflogKind::Amend,
        ReflogKind::Merge,
        ReflogKind::Rebase,
        ReflogKind::Reset,
        ReflogKind::CherryPick,
        ReflogKind::Revert,
        ReflogKind::Checkout,
    ] {
        assert!(data.entries.iter().any(|entry| entry.kind == kind), "no {kind:?} entry");
    }
    assert_eq!(data.branch.as_deref(), Some("clash"));
    assert!(!data.entries[0].restorable, "the entry HEAD is at is not one to go back to");
    assert!(data.entries.iter().skip(1).any(|entry| entry.restorable));
}

#[test]
fn an_empty_repository_has_no_history_and_says_so() {
    let data = read_reflog(&Repo::new().git());
    assert!(data.entries.is_empty() && data.undo.is_none());
    assert_eq!(data.undo_reason.as_deref(), Some("There is no history yet."));
}

#[test]
fn undoing_a_commit_keeps_its_changes_staged() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.commit_file("second", "b.txt", "two\n");
    let before = repo.sh(&["rev-parse", "HEAD~1"]).trim().to_string();
    let data = read_reflog(&repo.git());
    let plan = data.undo.expect("there is a commit to undo");
    assert_eq!((plan.mode, plan.title.as_str()), (UndoMode::Soft, "Undo commit"));
    assert!(plan.detail.contains("\"second\""), "{}", plan.detail);
    apply_undo(&repo.git(), &plan).unwrap();
    assert_eq!(head(&repo), before);
    assert_eq!(repo.sh(&["status", "--short"]).trim(), "A  b.txt", "the file is staged, nothing is lost");
}

#[test]
fn undoing_a_merge_puts_the_files_back_and_keeps_uncommitted_changes() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "feat"]);
    repo.commit_file("feat file", "f.txt", "f\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main file", "m.txt", "m\n");
    let before = head(&repo);
    repo.sh(&["merge", "-q", "--no-ff", "-m", "Merge feat", "feat"]);
    repo.write("a.txt", "uncommitted\n");
    let plan = read_reflog(&repo.git()).undo.unwrap();
    assert_eq!((plan.mode, plan.title.as_str()), (UndoMode::Keep, "Undo merge"));
    assert!(apply_undo(&repo.git(), &plan).unwrap().is_none());
    assert_eq!(head(&repo), before);
    assert!(!repo.path.join("f.txt").exists(), "the merged file is gone");
    assert_eq!(
        std::fs::read_to_string(repo.path.join("a.txt")).unwrap(),
        "uncommitted\n",
        "the uncommitted edit stays"
    );
}

#[test]
fn undoing_a_checkout_goes_back_and_says_when_the_branch_is_gone() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "side"]);
    let plan = read_reflog(&repo.git()).undo.unwrap();
    assert_eq!((plan.mode, plan.title.as_str()), (UndoMode::Checkout, "Undo checkout"));
    assert_eq!(plan.branch.as_deref(), Some("main"));
    assert!(apply_undo(&repo.git(), &plan).unwrap().is_none());
    assert_eq!(repo.sh(&["rev-parse", "--abbrev-ref", "HEAD"]).trim(), "main");
    // The branch HEAD came from is deleted before the undo runs.
    repo.sh(&["checkout", "-q", "side"]);
    let plan = read_reflog(&repo.git()).undo.unwrap();
    repo.sh(&["branch", "-q", "other"]);
    repo.sh(&["checkout", "-q", "other"]);
    repo.sh(&["branch", "-q", "-D", "side"]);
    let gone = atlas_core::reflog::UndoPlan { branch: Some("side".into()), ..plan };
    let note = apply_undo(&repo.git(), &gone).unwrap().expect("a note");
    assert!(note.starts_with("side no longer exists, so HEAD is detached at "), "{note}");
    assert_eq!(repo.sh(&["rev-parse", "--abbrev-ref", "HEAD"]).trim(), "HEAD");
}

#[test]
fn an_undo_waits_for_a_stopped_operation_and_for_local_changes_in_the_way() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.commit_file("second", "a.txt", "two\n");
    repo.write("a.txt", "local edit\n");
    let plan = read_reflog(&repo.git()).undo.unwrap();
    assert_eq!(plan.mode, UndoMode::Soft);
    // A soft reset keeps the files as they are, so a local edit is no obstacle; a keep reset with a clashing edit is.
    let clash = atlas_core::reflog::UndoPlan { mode: UndoMode::Keep, ..plan };
    let message = refused(apply_undo(&repo.git(), &clash));
    assert!(message.contains("Commit or stash your local changes"), "{message}");
    assert_eq!(std::fs::read_to_string(repo.path.join("a.txt")).unwrap(), "local edit\n");

    let busy = support::conflict("merge");
    let plan = atlas_core::reflog::UndoPlan {
        mode: UndoMode::Soft,
        title: "Undo".into(),
        detail: String::new(),
        hash: head(&busy),
        branch: None,
    };
    assert!(refused(apply_undo(&busy.git(), &plan)).contains("in progress"));
}

#[test]
fn restore_moves_the_branch_back_and_counts_the_commits_that_leave() {
    let repo = Repo::new();
    repo.commit_file("one", "a.txt", "one\n");
    let first = head(&repo);
    repo.commit_file("two", "b.txt", "two\n");
    repo.commit_file("three", "c.txt", "three\n");
    let plan = plan_restore(&repo.git(), &first).unwrap();
    assert_eq!((plan.branch.as_str(), plan.leaving), ("main", 2));
    assert!(plan.detail().starts_with("2 commits leave main and stay in the reflog for a while."), "{}", plan.detail());
    assert_eq!(plan.question(), format!("Put main back to {}?", &first[..7]));
    restore(&repo.git(), &first).unwrap();
    assert_eq!(head(&repo), first);
    assert!(!repo.path.join("c.txt").exists());
    // Moving forward again, to where the branch was.
    let tip = read_reflog(&repo.git())
        .entries
        .iter()
        .find(|entry| entry.subject.starts_with("commit: three"))
        .unwrap()
        .hash
        .clone();
    let forward = plan_restore(&repo.git(), &tip).unwrap();
    assert_eq!(forward.leaving, 0);
    assert!(forward.detail().starts_with(&format!("main moves forward to {}.", &tip[..7])));
}

#[test]
fn restore_stops_when_a_local_change_would_be_overwritten_and_changes_nothing() {
    let repo = Repo::new();
    repo.commit_file("one", "a.txt", "one\n");
    let first = head(&repo);
    repo.commit_file("two", "a.txt", "two\n");
    let second = head(&repo);
    repo.write("a.txt", "local edit\n");
    let message = refused(restore(&repo.git(), &first));
    assert!(message.contains("Commit or stash your local changes"), "{message}");
    assert_eq!(head(&repo), second);
    assert_eq!(std::fs::read_to_string(repo.path.join("a.txt")).unwrap(), "local edit\n");
}

#[test]
fn restore_needs_a_branch_and_no_stopped_operation() {
    let repo = Repo::new();
    repo.commit_file("one", "a.txt", "one\n");
    let first = head(&repo);
    repo.commit_file("two", "b.txt", "two\n");
    repo.sh(&["checkout", "-q", "--detach"]);
    assert!(refused(plan_restore(&repo.git(), &first)).contains("Check out a branch before restoring it."));
    let busy = support::conflict("merge");
    assert!(refused(plan_restore(&busy.git(), &head(&busy))).contains("in progress"));
}

#[test]
fn the_planner_gives_reasons_for_the_cases_it_cannot_undo() {
    let one = read_entries("aaaa\u{1f}HEAD@{1700000000}\u{1f}commit (initial): first", Some("main"));
    assert_eq!(plan_undo(&one).unwrap_err(), "This is the first entry of the history, so there is nothing before it.");
    let odd = read_entries(
        "bbbb\u{1f}HEAD@{1700000100}\u{1f}pull: Fast-forward\naaaa\u{1f}HEAD@{1700000000}\u{1f}clone: from x",
        Some("main"),
    );
    assert_eq!(plan_undo(&odd).unwrap().title, "Undo pull");
    let unknown = read_entries(
        "bbbb\u{1f}HEAD@{1700000100}\u{1f}merge --abort\naaaa\u{1f}HEAD@{1700000000}\u{1f}clone: from x",
        Some("main"),
    );
    assert_eq!(plan_undo(&unknown).unwrap().title, "Undo merge");
    let other = read_entries(
        "bbbb\u{1f}HEAD@{1700000100}\u{1f}stash: anything\naaaa\u{1f}HEAD@{1700000000}\u{1f}clone: from x",
        Some("main"),
    );
    assert_eq!(plan_undo(&other).unwrap_err(), "Git Atlas cannot undo \"stash: anything\".");
    let same = read_entries(
        "aaaa\u{1f}HEAD@{1700000100}\u{1f}commit: again\naaaa\u{1f}HEAD@{1700000000}\u{1f}clone: from x",
        Some("main"),
    );
    assert_eq!(plan_undo(&same).unwrap_err(), "The last action did not move anything.");
    let _ = Git::new(".");
}

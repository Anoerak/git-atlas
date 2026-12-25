mod support;

use atlas_core::ActionError;
use atlas_core::move_plan::{MoveKind, is_blocked, move_branch, move_confirm_label, move_headline, read_move_plan};
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn rev(repo: &Repo, name: &str) -> String {
    repo.sh(&["rev-parse", name]).trim().to_string()
}

/// main has three commits; `old` is at the first, `topic` branches off the first with its own commit.
fn history() -> Repo {
    let repo = Repo::new();
    repo.commit_file("first", "a.txt", "1\n");
    repo.sh(&["branch", "old"]);
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic work", "t.txt", "t\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("second", "b.txt", "2\n");
    repo.commit_file("third", "c.txt", "3\n");
    repo
}

#[test]
fn a_branch_that_is_behind_moves_forward_and_the_plan_lists_what_it_gains() {
    let repo = history();
    let plan = read_move_plan(&repo.git(), "old", "main").unwrap();
    assert_eq!((plan.kind, plan.current, plan.add_count, plan.leave_count), (MoveKind::Forward, false, 2, 0));
    assert_eq!(plan.adds.iter().map(|commit| commit.subject.as_str()).collect::<Vec<_>>(), ["third", "second"]);
    assert_eq!(move_headline(&plan), (true, "Fast-forward".to_string(), "the branch only moves ahead".to_string()));
    assert_eq!(move_confirm_label(&plan), "Move branch");
    assert!(!is_blocked(&plan));
}

#[test]
fn moving_another_branch_rewrites_its_ref_and_leaves_the_checkout_and_the_old_position_in_the_reflog() {
    let repo = history();
    let (main, old_tip) = (rev(&repo, "main"), rev(&repo, "old"));
    repo.write("scratch.txt", "uncommitted\n");
    let said = move_branch(&repo.git(), "old", &main).unwrap();
    assert!(said.starts_with("Moved old to "), "{said}");
    assert_eq!(rev(&repo, "old"), main);
    assert_eq!(rev(&repo, "HEAD"), main, "the branch that is checked out did not move");
    assert!(repo.path.join("scratch.txt").exists(), "the work tree is as it was");
    assert!(repo.sh(&["reflog", "show", "old"]).contains("Git Atlas: move old to"));
    assert!(repo.sh(&["cat-file", "-t", &old_tip]).starts_with("commit"));
}

#[test]
fn a_branch_can_be_moved_back_or_sideways_and_the_plan_says_what_leaves() {
    let repo = history();
    let plan = read_move_plan(&repo.git(), "main", "old").unwrap();
    assert_eq!((plan.kind, plan.leave_count, plan.add_count), (MoveKind::Back, 2, 0));
    assert_eq!(move_headline(&plan).1, "Moves the branch back");
    let plan = read_move_plan(&repo.git(), "topic", "main").unwrap();
    assert_eq!((plan.kind, plan.add_count, plan.leave_count), (MoveKind::Diverged, 2, 1));
    assert_eq!(move_confirm_label(&plan), "Move branch anyway");
    let other = read_move_plan(&repo.git(), "old", "topic").unwrap();
    assert_eq!(other.kind, MoveKind::Forward);
    move_branch(&repo.git(), "topic", &rev(&repo, "main")).unwrap();
    assert_eq!(rev(&repo, "topic"), rev(&repo, "main"));
}

#[test]
fn the_checked_out_branch_only_moves_forward_and_a_move_to_the_same_commit_is_refused() {
    let repo = history();
    let main = rev(&repo, "main");
    repo.sh(&["checkout", "-q", "old"]);
    let plan = read_move_plan(&repo.git(), "old", &main).unwrap();
    assert!(plan.current && plan.kind == MoveKind::Forward);
    move_branch(&repo.git(), "old", &main).unwrap();
    assert_eq!(rev(&repo, "HEAD"), main, "the files followed the branch");
    assert!(repo.path.join("c.txt").exists());
    let first = repo.sh(&["rev-list", "--max-parents=0", "HEAD"]).trim().to_string();
    assert!(refused(move_branch(&repo.git(), "old", &first)).contains("can only move forward"));
    assert!(refused(move_branch(&repo.git(), "old", &main)).contains("already at"));
    assert_eq!(rev(&repo, "old"), main, "nothing moved");
}

#[test]
fn names_that_look_like_options_and_unknown_branches_are_refused_before_git_is_asked() {
    let repo = history();
    assert!(refused(read_move_plan(&repo.git(), "--output=x", "main")).contains("not a branch"));
    assert!(refused(read_move_plan(&repo.git(), "old", "-x")).contains("not a branch"));
    assert!(read_move_plan(&repo.git(), "nothing", "main").is_err());
    assert!(!repo.path.join("x").exists());
}

#[test]
fn the_upstream_is_named_and_stays_where_it_is() {
    let repo = history();
    repo.sh(&["remote", "add", "origin", "https://example.invalid/r.git"]);
    repo.sh(&["update-ref", "refs/remotes/origin/old", &rev(&repo, "old")]);
    repo.sh(&["branch", "-q", "--set-upstream-to=origin/old", "old"]);
    let plan = read_move_plan(&repo.git(), "old", "main").unwrap();
    let upstream = plan.upstream.clone().expect("an upstream");
    assert_eq!(upstream.name, "origin/old");
    assert!(atlas_core::move_plan::move_upstream_row(&plan).unwrap().contains("the branch will be 2 ahead of it"));
    move_branch(&repo.git(), "old", &rev(&repo, "main")).unwrap();
    assert_eq!(rev(&repo, "origin/old"), upstream.hash);
}

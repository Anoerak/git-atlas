mod support;

use atlas_core::ActionError;
use atlas_core::operation::{OperationKind, read_operation};
use atlas_core::ref_actions::{CheckoutKind, RefAction, ResetMode, branch_name_error, checkout, create_branch, create_tag, cherry_pick, delete_branch, delete_tag, merge, reset, revert, tag_name_error, unmerged_commits};
use atlas_core::remote_url::remote_commit_page;
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// main and topic both change a.txt, so combining them stops on a conflict.
fn conflicting() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic change", "a.txt", "topic\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main change", "a.txt", "main\n");
    repo
}

/// main has "one" and then "two"; topic has its own file on top of "one".
fn forked() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic file", "t.txt", "t\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("second", "b.txt", "two\n");
    repo
}

fn head(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
}

fn branch(repo: &Repo) -> String {
    repo.sh(&["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string()
}

#[test]
fn a_branch_a_tag_and_a_commit_can_be_checked_out() {
    let repo = forked();
    let git = repo.git();
    checkout(&git, "topic", CheckoutKind::Branch).unwrap();
    assert_eq!(branch(&repo), "topic");
    repo.sh(&["tag", "v1", "main"]);
    checkout(&git, "v1", CheckoutKind::Tag).unwrap();
    assert_eq!(branch(&repo), "HEAD", "a tag is checked out detached");
    let main = repo.sh(&["rev-parse", "main"]).trim().to_string();
    assert_eq!(head(&repo), main);
    checkout(&git, "topic", CheckoutKind::Branch).unwrap();
    checkout(&git, &main, CheckoutKind::Commit).unwrap();
    assert_eq!(branch(&repo), "HEAD");
}

#[test]
fn a_remote_branch_becomes_a_local_one_that_follows_it_and_an_existing_one_is_reused() {
    let remote = forked();
    let repo = Repo::new();
    repo.sh(&["remote", "add", "origin", remote.path.to_str().unwrap()]);
    repo.sh(&["fetch", "-q", "origin"]);
    let git = repo.git();
    checkout(&git, "origin/topic", CheckoutKind::Remote).unwrap();
    assert_eq!(branch(&repo), "topic");
    assert_eq!(repo.sh(&["rev-parse", "--abbrev-ref", "topic@{u}"]).trim(), "origin/topic");
    checkout(&git, "origin/main", CheckoutKind::Remote).unwrap();
    checkout(&git, "origin/topic", CheckoutKind::Remote).unwrap();
    assert_eq!(branch(&repo), "topic", "the local branch that exists is checked out, not made again");
    assert_eq!(refused(checkout(&git, "nowhere/topic", CheckoutKind::Remote)), "nowhere/topic is not a remote branch.");
}

#[test]
fn a_checkout_that_would_lose_local_changes_says_what_to_do() {
    let repo = conflicting();
    repo.write("a.txt", "mine\n");
    let message = refused(checkout(&repo.git(), "topic", CheckoutKind::Branch));
    assert!(message.ends_with("Commit or stash your local changes, then try again."), "{message}");
    assert_eq!(branch(&repo), "main");
}

#[test]
fn names_are_checked_before_git_is_asked() {
    let repo = forked();
    let git = repo.git();
    assert_eq!(branch_name_error(&git, "  "), Some("Enter a name.".into()));
    assert_eq!(branch_name_error(&git, "a b"), Some("\"a b\" is not a valid branch name.".into()));
    assert_eq!(branch_name_error(&git, "-x"), Some("\"-x\" is not a valid branch name.".into()));
    assert_eq!(branch_name_error(&git, "feature/new-thing"), None);
    assert_eq!(tag_name_error(&git, "v1.0"), None);
    assert_eq!(tag_name_error(&git, "bad..name"), Some("\"bad..name\" is not a valid tag name.".into()));
    assert_eq!(refused(create_branch(&git, "a b", "HEAD")), "\"a b\" is not a valid branch name.");
}

#[test]
fn a_new_branch_starts_where_asked_and_is_checked_out() {
    let repo = forked();
    let base = repo.sh(&["rev-parse", "main~1"]).trim().to_string();
    create_branch(&repo.git(), " fix/it ", &base).unwrap();
    assert_eq!((branch(&repo).as_str(), head(&repo)), ("fix/it", base));
    assert!(create_branch(&repo.git(), "fix/it", "HEAD").is_err(), "a name that exists is refused by git");
}

#[test]
fn a_tag_is_light_or_annotated_and_can_be_deleted() {
    let repo = forked();
    let git = repo.git();
    create_tag(&git, "v1", "main", None).unwrap();
    create_tag(&git, "v2", "main", Some("Second release")).unwrap();
    assert_eq!(repo.sh(&["cat-file", "-t", "v1"]).trim(), "commit");
    assert_eq!(repo.sh(&["cat-file", "-t", "v2"]).trim(), "tag");
    assert!(create_tag(&git, "v1", "main", None).is_err());
    delete_tag(&git, "v1").unwrap();
    assert!(repo.git().probe(&["rev-parse", "-q", "--verify", "refs/tags/v1"]).is_none());
}

#[test]
fn deleting_a_branch_counts_the_commits_only_it_holds() {
    let repo = forked();
    let git = repo.git();
    assert_eq!(unmerged_commits(&git, "topic"), 1, "the topic file is on no other branch");
    repo.sh(&["branch", "copy", "topic"]);
    assert_eq!(unmerged_commits(&git, "topic"), 0, "another branch holds it now");
    repo.sh(&["branch", "-D", "copy"]);
    delete_branch(&git, "topic").unwrap();
    assert!(repo.git().probe(&["rev-parse", "-q", "--verify", "refs/heads/topic"]).is_none());
    assert!(delete_branch(&git, "main").is_err(), "the branch that is checked out cannot go");
    assert_eq!(unmerged_commits(&git, "nothing"), 0);
}

#[test]
fn a_merge_joins_the_branches_and_a_conflict_leaves_it_to_continue_or_abort() {
    let repo = forked();
    merge(&repo.git(), "topic").unwrap();
    assert!(repo.path.join("t.txt").exists());
    assert_eq!(repo.sh(&["rev-list", "--parents", "-n", "1", "HEAD"]).split_whitespace().count(), 3, "a merge commit");

    let conflict = conflicting();
    let message = refused(merge(&conflict.git(), "topic"));
    assert_eq!(message, "Merge stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
    assert_eq!(read_operation(&conflict.git()), Some(OperationKind::Merge));
    let again = refused(merge(&conflict.git(), "topic"));
    assert_eq!(again, "A merge is in progress. Finish or abort it first.");
}

#[test]
fn history_actions_need_a_branch_and_no_operation_half_done() {
    let repo = forked();
    let main = head(&repo);
    repo.sh(&["checkout", "-q", "--detach"]);
    assert_eq!(refused(merge(&repo.git(), "topic")), "Check out a branch before merging.");
    assert_eq!(refused(reset(&repo.git(), &main, ResetMode::Hard)), "Check out a branch before resetting.");
}

#[test]
fn a_cherry_pick_copies_one_commit_and_a_conflict_stops_it() {
    let repo = forked();
    let pick = repo.sh(&["rev-parse", "topic"]).trim().to_string();
    cherry_pick(&repo.git(), &pick, false).unwrap();
    assert!(repo.path.join("t.txt").exists());
    assert_eq!(repo.sh(&["log", "-1", "--format=%s"]).trim(), "topic file");

    let conflict = conflicting();
    let pick = conflict.sh(&["rev-parse", "topic"]).trim().to_string();
    let message = refused(cherry_pick(&conflict.git(), &pick, false));
    assert_eq!(message, "Cherry-pick stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
    assert_eq!(read_operation(&conflict.git()), Some(OperationKind::CherryPick));
}

#[test]
fn a_merge_commit_is_cherry_picked_and_reverted_against_its_first_parent() {
    let repo = forked();
    repo.sh(&["merge", "--no-ff", "-q", "-m", "join", "topic"]);
    let merged = head(&repo);
    repo.sh(&["checkout", "-q", "-b", "other", "main~1"]);
    assert!(cherry_pick(&repo.git(), &merged, false).is_err(), "git wants -m for a merge commit");
    cherry_pick(&repo.git(), &merged, true).unwrap();
    assert!(repo.path.join("t.txt").exists());
    repo.sh(&["checkout", "-q", "main"]);
    revert(&repo.git(), &merged, true).unwrap();
    assert!(!repo.path.join("t.txt").exists());
}

#[test]
fn a_revert_adds_a_commit_that_undoes_one_and_a_conflict_stops_it() {
    let repo = forked();
    let second = head(&repo);
    revert(&repo.git(), &second, false).unwrap();
    assert!(!repo.path.join("b.txt").exists());
    assert!(repo.sh(&["log", "-1", "--format=%s"]).starts_with("Revert \"second\""));

    let conflict = Repo::new();
    conflict.commit_file("base", "a.txt", "one\n");
    conflict.commit_file("first change", "a.txt", "two\n");
    let first = head(&conflict);
    conflict.commit_file("second change", "a.txt", "three\n");
    let message = refused(revert(&conflict.git(), &first, false));
    assert_eq!(message, "Revert stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
    assert_eq!(read_operation(&conflict.git()), Some(OperationKind::Revert));
}

#[test]
fn reset_moves_the_branch_and_each_mode_keeps_what_it_says() {
    for (mode, index_keeps, file_keeps) in [(ResetMode::Soft, true, true), (ResetMode::Mixed, false, true), (ResetMode::Hard, false, false)] {
        let repo = forked();
        let before = repo.sh(&["rev-parse", "main~1"]).trim().to_string();
        reset(&repo.git(), &before, mode).unwrap();
        assert_eq!(head(&repo), before);
        let staged = repo.sh(&["diff", "--cached", "--name-only"]).contains("b.txt");
        assert_eq!(staged, index_keeps, "{mode:?} index");
        assert_eq!(repo.path.join("b.txt").exists(), file_keeps, "{mode:?} file");
    }
}

#[test]
fn a_menu_action_runs_through_the_enum_and_names_what_it_does() {
    let repo = forked();
    let git = repo.git();
    let actions = [
        RefAction::CreateBranch { name: "x".into(), from: "main".into() },
        RefAction::Checkout { target: "main".into(), kind: CheckoutKind::Branch },
        RefAction::CreateTag { name: "t1".into(), at: "main".into(), message: Some("First".into()) },
        RefAction::Merge { target: "topic".into() },
        RefAction::DeleteTag { name: "t1".into() },
        RefAction::DeleteBranch { name: "x".into() },
    ];
    for action in &actions {
        action.run(&git).unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    assert_eq!(actions.iter().map(RefAction::label).collect::<Vec<_>>(), ["Creating the branch", "Checking out", "Creating the tag", "Merging", "Deleting the tag", "Deleting the branch"]);
    assert_eq!(RefAction::Merge { target: "x".into() }.noun(), "Merge");
    assert_eq!(RefAction::DeleteBranch { name: "x".into() }.noun(), "Branch deletion");
    let tail = RefAction::Reset { hash: "HEAD~1".into(), mode: ResetMode::Soft };
    assert_eq!((RefAction::CherryPick { hash: "h".into(), is_merge: false }.label(), RefAction::Revert { hash: "h".into(), is_merge: false }.label(), tail.label()), ("Cherry-picking", "Reverting", "Resetting"));
}

#[test]
fn the_page_of_a_commit_comes_from_origin_or_the_first_remote() {
    let repo = forked();
    assert_eq!(refused(remote_commit_page(&repo.git(), "abc")), "This repository has no remote.");
    repo.sh(&["remote", "add", "up", "git@github.com:acme/harbor.git"]);
    assert_eq!(remote_commit_page(&repo.git(), "abc").unwrap(), "https://github.com/acme/harbor/commit/abc");
    repo.sh(&["remote", "add", "origin", "https://gitlab.com/g/s/p.git"]);
    assert_eq!(remote_commit_page(&repo.git(), "abc").unwrap(), "https://gitlab.com/g/s/p/-/commit/abc");
    repo.sh(&["remote", "set-url", "origin", "/srv/git/p.git"]);
    assert_eq!(refused(remote_commit_page(&repo.git(), "abc")), "Cannot build a web address from the URL of remote origin.");
}

mod support;

use atlas_core::ActionError;
use atlas_core::operation::{OperationKind, read_operation};
use atlas_core::ref_actions::{
    CheckoutKind, MergeMode, RefAction, ResetMode, branch_name_error, checkout, cherry_pick, create_branch, create_tag,
    delete_branch, delete_remote_branch, delete_remote_question, delete_tag, merge, push_tag, rename_branch,
    rename_note, reset, revert, tag_name_error, unmerged_commits,
};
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
    merge(&repo.git(), "topic", MergeMode::FastForward).unwrap();
    assert!(repo.path.join("t.txt").exists());
    assert_eq!(repo.sh(&["rev-list", "--parents", "-n", "1", "HEAD"]).split_whitespace().count(), 3, "a merge commit");

    let conflict = conflicting();
    let message = refused(merge(&conflict.git(), "topic", MergeMode::FastForward));
    assert_eq!(message, "Merge stopped on conflicts. Resolve them in the Changes page, then continue or abort.");
    assert_eq!(read_operation(&conflict.git()), Some(OperationKind::Merge));
    let again = refused(merge(&conflict.git(), "topic", MergeMode::FastForward));
    assert_eq!(again, "A merge is in progress. Finish or abort it first.");
}

#[test]
fn a_merge_that_could_fast_forward_moves_the_branch_unless_a_merge_commit_is_asked_for() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("ahead", "t.txt", "t\n");
    repo.sh(&["checkout", "-q", "main"]);
    let parents = |repo: &Repo| repo.sh(&["rev-list", "--parents", "-n", "1", "HEAD"]).split_whitespace().count();

    merge(&repo.git(), "topic", MergeMode::FastForward).unwrap();
    assert_eq!(parents(&repo), 2, "the branch moved forward and made no merge commit");
    assert_eq!(repo.sh(&["rev-parse", "HEAD"]).trim(), repo.sh(&["rev-parse", "topic"]).trim());

    repo.sh(&["reset", "-q", "--hard", "HEAD~1"]);
    merge(&repo.git(), "topic", MergeMode::NoFastForward).unwrap();
    assert_eq!(parents(&repo), 3, "a merge commit although the branch could have moved forward");
    assert_ne!(repo.sh(&["rev-parse", "HEAD"]).trim(), repo.sh(&["rev-parse", "topic"]).trim());
}

#[test]
fn history_actions_need_a_branch_and_no_operation_half_done() {
    let repo = forked();
    let main = head(&repo);
    repo.sh(&["checkout", "-q", "--detach"]);
    assert_eq!(refused(merge(&repo.git(), "topic", MergeMode::FastForward)), "Check out a branch before merging.");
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
    for (mode, index_keeps, file_keeps) in
        [(ResetMode::Soft, true, true), (ResetMode::Mixed, false, true), (ResetMode::Hard, false, false)]
    {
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
        RefAction::Merge { target: "topic".into(), mode: MergeMode::FastForward },
        RefAction::DeleteTag { name: "t1".into() },
        RefAction::DeleteBranch { name: "x".into() },
    ];
    for action in &actions {
        action.run(&git).unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    assert_eq!(
        actions.iter().map(RefAction::label).collect::<Vec<_>>(),
        [
            "Creating the branch",
            "Checking out",
            "Creating the tag",
            "Merging",
            "Deleting the tag",
            "Deleting the branch"
        ]
    );
    assert_eq!(RefAction::Merge { target: "x".into(), mode: MergeMode::NoFastForward }.noun(), "Merge");
    assert_eq!(RefAction::DeleteBranch { name: "x".into() }.noun(), "Branch deletion");
    let tail = RefAction::Reset { hash: "HEAD~1".into(), mode: ResetMode::Soft };
    assert_eq!(
        (
            RefAction::CherryPick { hash: "h".into(), is_merge: false }.label(),
            RefAction::Revert { hash: "h".into(), is_merge: false }.label(),
            tail.label()
        ),
        ("Cherry-picking", "Reverting", "Resetting")
    );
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
    assert_eq!(
        refused(remote_commit_page(&repo.git(), "abc")),
        "Cannot build a web address from the URL of remote origin."
    );
}

/// main pushed to a bare remote called origin, as the remote tests have it.
fn with_origin() -> Repo {
    let repo = forked();
    repo.sh_in(&repo.root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    let remote = repo.root.join("origin.git");
    repo.sh(&["remote", "add", "origin", remote.to_str().unwrap()]);
    repo.sh(&["push", "-q", "-u", "origin", "main", "topic"]);
    repo
}

fn on_origin(repo: &Repo, pattern: &str) -> String {
    repo.sh(&["ls-remote", "origin", pattern]).trim().to_string()
}

#[test]
fn a_branch_is_renamed_even_when_it_is_checked_out_and_a_taken_or_bad_name_is_refused() {
    let repo = forked();
    let git = repo.git();
    rename_branch(&git, "topic", "feature/topic").unwrap();
    assert!(git.probe(&["rev-parse", "-q", "--verify", "refs/heads/topic"]).is_none());
    assert!(git.probe(&["rev-parse", "-q", "--verify", "refs/heads/feature/topic"]).is_some());
    let was = head(&repo);
    rename_branch(&git, "main", "trunk").unwrap();
    assert_eq!(
        (branch(&repo).as_str(), head(&repo)),
        ("trunk", was),
        "the branch checked out keeps its commits and stays checked out"
    );
    assert_eq!(refused(rename_branch(&git, "trunk", "feature/topic")), "A branch named feature/topic exists already.");
    assert_eq!(refused(rename_branch(&git, "trunk", "bad name")), "\"bad name\" is not a valid branch name.");
    assert_eq!(refused(rename_branch(&git, "trunk", "  ")), "Enter a name.");
    assert_eq!(refused(rename_branch(&git, "trunk", "trunk")), "The branch already has that name.");
    assert_eq!(branch(&repo), "trunk", "nothing changed after the refusals");
    rename_branch(&git, "trunk", "  spaced  ").unwrap();
    assert_eq!(branch(&repo), "spaced", "a name is trimmed");
}

#[test]
fn renaming_a_branch_that_follows_a_remote_says_the_remote_keeps_its_name() {
    let repo = with_origin();
    let git = repo.git();
    assert_eq!(
        rename_note(&git, "main").unwrap(),
        "main follows origin/main. Only the local name changes: the branch keeps its name on the remote."
    );
    rename_branch(&git, "main", "trunk").unwrap();
    assert!(!on_origin(&repo, "refs/heads/main").is_empty(), "the remote still has main");
    assert_eq!(on_origin(&repo, "refs/heads/trunk"), "");
    repo.sh(&["branch", "local-only", "topic"]);
    assert_eq!(rename_note(&git, "local-only"), None, "a branch that follows nothing has nothing to say");
    assert_eq!(rename_note(&git, "no-such-branch"), None);
}

#[test]
fn a_remote_branch_is_deleted_on_the_remote_with_or_without_the_remotes_name_in_front() {
    let repo = with_origin();
    let git = repo.git();
    assert!(!on_origin(&repo, "refs/heads/topic").is_empty());
    delete_remote_branch(&git, "origin", "origin/topic").unwrap();
    assert_eq!(on_origin(&repo, "refs/heads/topic"), "");
    repo.sh(&["push", "-q", "origin", "main:refs/heads/extra"]);
    delete_remote_branch(&git, "origin", "extra").unwrap();
    assert_eq!(on_origin(&repo, "refs/heads/extra"), "");
    assert!(!on_origin(&repo, "refs/heads/main").is_empty(), "the others stay");
    delete_remote_branch(&git, "origin", "origin/topic")
        .expect("git itself takes a branch that is gone already as done");
    assert!(
        matches!(delete_remote_branch(&git, "nowhere", "topic"), Err(ActionError::Git(_))),
        "a remote that does not exist is an error"
    );
    assert_eq!(
        delete_remote_question("origin", "origin/topic"),
        ("Delete topic from origin?".to_string(), "This removes the branch on the remote for everyone.".to_string())
    );
    assert_eq!(delete_remote_question("origin", "topic").0, "Delete topic from origin?");
    assert_eq!(delete_remote_question("up/stream", "up/stream/a/b").0, "Delete a/b from up/stream?");
}

#[test]
fn a_tag_is_pushed_alone_and_one_that_is_not_there_or_has_no_remote_is_refused() {
    let repo = with_origin();
    let git = repo.git();
    create_tag(&git, "v1", "main", None).unwrap();
    create_tag(&git, "v2", "topic", Some("Second")).unwrap();
    push_tag(&git, "origin", "v1").unwrap();
    assert!(!on_origin(&repo, "refs/tags/v1").is_empty());
    assert_eq!(on_origin(&repo, "refs/tags/v2"), "", "only the tag that was named goes");
    push_tag(&git, "origin", "v2").unwrap();
    assert!(on_origin(&repo, "refs/tags/v2").contains("refs/tags/v2"));
    push_tag(&git, "origin", "v1").unwrap();
    assert_eq!(refused(push_tag(&git, "origin", "v9")), "There is no tag named v9.");
    assert!(matches!(push_tag(&git, "nowhere", "v1"), Err(ActionError::Git(_))));
    // The remote has v1 at main; a v1 moved here is refused and the remote's tag is not moved.
    let remote_v1 = on_origin(&repo, "refs/tags/v1");
    repo.sh(&["tag", "-f", "v1", "topic"]);
    assert!(push_tag(&git, "origin", "v1").is_err());
    assert_eq!(on_origin(&repo, "refs/tags/v1"), remote_v1);
}

#[test]
fn the_new_menu_actions_run_through_the_enum_and_say_what_they_did() {
    let repo = with_origin();
    let git = repo.git();
    create_tag(&git, "r1", "main", None).unwrap();
    let push = RefAction::PushTag { remote: "origin".into(), name: "r1".into() };
    let delete = RefAction::DeleteRemoteBranch { remote: "origin".into(), name: "origin/topic".into() };
    let rename = RefAction::RenameBranch { from: "topic".into(), to: "kept".into() };
    for action in [&push, &delete, &rename] {
        action.run(&git).unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    assert_eq!(
        (push.label(), delete.label(), rename.label()),
        ("Pushing the tag", "Deleting the remote branch", "Renaming the branch")
    );
    assert_eq!((push.noun(), delete.noun(), rename.noun()), ("Tag push", "Remote branch deletion", "Branch rename"));
    assert_eq!(push.done_note().as_deref(), Some("Pushed the tag r1 to origin."));
    assert_eq!(delete.done_note().as_deref(), Some("Deleted topic from origin."));
    assert_eq!(rename.done_note(), None);
    assert_eq!(RefAction::DeleteTag { name: "x".into() }.done_note(), None);
}

#[test]
fn a_rebase_replays_the_branch_on_top_of_the_target_and_stops_on_a_conflict_to_be_continued() {
    let repo = forked();
    repo.sh(&["checkout", "-q", "topic"]);
    let main = repo.sh(&["rev-parse", "main"]).trim().to_string();
    atlas_core::ref_actions::rebase(&repo.git(), "main").unwrap();
    assert_eq!(repo.sh(&["rev-parse", "HEAD^"]).trim(), main, "the branch sits on main now");
    assert!(repo.path.join("t.txt").exists() && repo.path.join("b.txt").exists());

    let clash = conflicting();
    clash.sh(&["checkout", "-q", "topic"]);
    let said = refused(atlas_core::ref_actions::rebase(&clash.git(), "main"));
    assert!(said.starts_with("Rebase stopped on conflicts"), "{said}");
    assert_eq!(read_operation(&clash.git()), Some(OperationKind::Rebase));
    assert!(refused(atlas_core::ref_actions::rebase(&clash.git(), "main")).contains("in progress"));
}

#[test]
fn a_rebase_needs_a_branch_and_a_clean_tree() {
    let repo = forked();
    repo.sh(&["checkout", "-q", "topic"]);
    repo.write("t.txt", "changed\n");
    let said = refused(atlas_core::ref_actions::rebase(&repo.git(), "main"));
    assert!(said.contains("clean working tree"), "{said}");
    repo.sh(&["checkout", "-q", "--", "t.txt"]);
    repo.sh(&["checkout", "-q", "--detach"]);
    assert!(refused(atlas_core::ref_actions::rebase(&repo.git(), "main")).contains("Check out a branch"));
}

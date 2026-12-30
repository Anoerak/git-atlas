mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use atlas_core::ActionError;
use atlas_core::operation::{OperationKind, read_operation};
use atlas_core::remote_actions::{
    CombineHow, PullOutcome, PushOutcome, combine_with_upstream, fetch_all, force_push_with_lease, list_remotes,
    publish, pull, push, upstream_of,
};
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// A repository with one commit on main, pushed to a bare remote called origin, and a second clone of that remote.
struct Pair {
    repo: Repo,
    remote: PathBuf,
    other: PathBuf,
}

impl Pair {
    fn new() -> Self {
        let repo = Repo::new();
        repo.commit_file("base", "a.txt", "one\n");
        repo.sh_in(&repo.root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
        let remote = repo.root.join("origin.git");
        repo.sh(&["remote", "add", "origin", remote.to_str().unwrap()]);
        repo.sh(&["push", "-q", "-u", "origin", "main"]);
        repo.sh_in(&repo.root, &["clone", "-q", remote.to_str().unwrap(), "other"]);
        let other = repo.root.join("other");
        Pair { repo, remote, other }
    }

    /// A commit by the other clone, pushed.
    fn elsewhere(&self, message: &str) {
        self.repo.commit_in(&self.other, message);
        self.repo.sh_in(&self.other, &["push", "-q", "origin", "main"]);
    }

    fn head(&self) -> String {
        self.repo.sh(&["rev-parse", "HEAD"]).trim().to_string()
    }

    fn remote_main(&self) -> String {
        self.repo.sh_in(&self.remote, &["rev-parse", "main"]).trim().to_string()
    }

    fn parents(&self) -> usize {
        self.repo.sh(&["rev-list", "--parents", "-n", "1", "HEAD"]).split_whitespace().count() - 1
    }
}

#[test]
fn fetch_brings_new_commits_and_drops_branches_deleted_on_the_remote() {
    let pair = Pair::new();
    pair.elsewhere("new on main");
    pair.repo.sh_in(&pair.other, &["push", "-q", "origin", "main:topic"]);
    fetch_all(&pair.repo.git()).unwrap();
    assert_eq!(pair.repo.sh(&["rev-parse", "origin/main"]).trim(), pair.remote_main());
    assert!(pair.repo.sh(&["branch", "-r"]).contains("origin/topic"));
    pair.repo.sh_in(&pair.other, &["push", "-q", "origin", "--delete", "topic"]);
    fetch_all(&pair.repo.git()).unwrap();
    assert!(!pair.repo.sh(&["branch", "-r"]).contains("origin/topic"), "the deleted branch is dropped");
}

#[test]
fn fetch_with_no_remote_is_not_an_error() {
    let repo = Repo::new();
    repo.commit("only");
    fetch_all(&repo.git()).unwrap();
}

#[test]
fn a_run_that_reaches_a_remote_never_waits_for_a_password() {
    let repo = Repo::new();
    repo.commit("only");
    let (marker, script) = (repo.root.join("seen"), repo.root.join("ssh.sh"));
    fs::write(&script, format!("#!/bin/sh\necho \"$GIT_TERMINAL_PROMPT\" > {}\nexit 1\n", marker.display())).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    repo.sh(&["remote", "add", "origin", "ssh://nobody@example.invalid/x.git"]);
    repo.sh(&["config", "core.sshCommand", script.to_str().unwrap()]);
    assert!(fetch_all(&repo.git()).is_err());
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "0", "git was told not to ask on a terminal");
}

#[test]
fn pull_moves_a_branch_that_only_fell_behind() {
    let pair = Pair::new();
    pair.elsewhere("remote one");
    assert_eq!(pull(&pair.repo.git()).unwrap(), PullOutcome::Done);
    assert_eq!(pair.head(), pair.remote_main());
}

#[test]
fn pull_says_what_is_missing_instead_of_failing_in_git_words() {
    let pair = Pair::new();
    pair.repo.sh(&["checkout", "-q", "-b", "solo"]);
    assert!(refused(pull(&pair.repo.git())).contains("solo has no upstream branch"));
    pair.repo.sh(&["checkout", "-q", "--detach"]);
    assert_eq!(refused(pull(&pair.repo.git())), "Check out a branch before pulling.");
    assert_eq!(refused(push(&pair.repo.git())), "Check out a branch before pushing.");
}

#[test]
fn pull_of_two_histories_asks_how_to_combine_them_and_a_merge_keeps_both() {
    let pair = Pair::new();
    pair.repo.commit("local one");
    pair.elsewhere("remote one");
    assert_eq!(pull(&pair.repo.git()).unwrap(), PullOutcome::Diverged);
    assert_eq!(pair.parents(), 1, "nothing was combined yet");
    combine_with_upstream(&pair.repo.git(), CombineHow::Merge).unwrap();
    assert_eq!(pair.parents(), 2, "a merge commit");
    assert!(pair.repo.sh(&["log", "--format=%s"]).contains("remote one"));
}

#[test]
fn a_rebase_puts_the_local_commits_on_top_of_the_remote_ones() {
    let pair = Pair::new();
    pair.repo.commit("local one");
    pair.elsewhere("remote one");
    assert_eq!(pull(&pair.repo.git()).unwrap(), PullOutcome::Diverged);
    combine_with_upstream(&pair.repo.git(), CombineHow::Rebase).unwrap();
    assert_eq!(pair.parents(), 1, "a straight line");
    assert_eq!(
        pair.repo.sh(&["log", "--format=%s", "-3"]).lines().collect::<Vec<_>>(),
        ["local one", "remote one", "base"]
    );
}

#[test]
fn a_pull_that_stops_on_conflicts_says_so_and_leaves_the_merge_to_resolve() {
    let pair = Pair::new();
    pair.repo.sh(&["config", "pull.rebase", "false"]);
    pair.repo.commit_file("local edit", "a.txt", "local\n");
    pair.repo.write_in(&pair.other, "a.txt", "remote\n");
    pair.repo.sh_in(&pair.other, &["commit", "-qam", "remote edit"]);
    pair.repo.sh_in(&pair.other, &["push", "-q", "origin", "main"]);
    let message = refused(pull(&pair.repo.git()));
    assert!(message.starts_with("Pull stopped on conflicts."), "{message}");
    assert_eq!(read_operation(&pair.repo.git()), Some(OperationKind::Merge));
}

#[test]
fn a_rebase_that_stops_on_conflicts_says_so_too() {
    let pair = Pair::new();
    pair.repo.commit_file("local edit", "a.txt", "local\n");
    pair.repo.write_in(&pair.other, "a.txt", "remote\n");
    pair.repo.sh_in(&pair.other, &["commit", "-qam", "remote edit"]);
    pair.repo.sh_in(&pair.other, &["push", "-q", "origin", "main"]);
    assert_eq!(pull(&pair.repo.git()).unwrap(), PullOutcome::Diverged);
    let message = refused(combine_with_upstream(&pair.repo.git(), CombineHow::Rebase));
    assert!(message.starts_with("Pull stopped on conflicts."), "{message}");
    assert_eq!(read_operation(&pair.repo.git()), Some(OperationKind::Rebase));
}

#[test]
fn push_sends_the_commits_to_the_upstream() {
    let pair = Pair::new();
    pair.repo.commit("local one");
    assert_eq!(push(&pair.repo.git()).unwrap(), PushOutcome::Done);
    assert_eq!(pair.head(), pair.remote_main());
}

#[test]
fn a_push_the_remote_refuses_because_it_is_ahead_says_to_pull_first() {
    let pair = Pair::new();
    pair.elsewhere("remote one");
    pair.repo.commit("local one");
    assert_eq!(refused(push(&pair.repo.git())), "The remote has commits you do not have. Pull first, then push again.");
}

#[test]
fn a_branch_with_no_upstream_is_published_to_the_only_remote() {
    let pair = Pair::new();
    pair.repo.sh(&["checkout", "-q", "-b", "feature"]);
    pair.repo.commit("on feature");
    assert_eq!(push(&pair.repo.git()).unwrap(), PushOutcome::Done);
    assert_eq!(upstream_of(&pair.repo.git()).as_deref(), Some("origin/feature"));
}

#[test]
fn with_two_remotes_the_caller_chooses_and_only_a_known_remote_is_taken() {
    let pair = Pair::new();
    pair.repo.sh_in(&pair.repo.root, &["init", "-q", "--bare", "-b", "main", "backup.git"]);
    pair.repo.sh(&["remote", "add", "backup", pair.repo.root.join("backup.git").to_str().unwrap()]);
    pair.repo.sh(&["checkout", "-q", "-b", "feature"]);
    pair.repo.commit("on feature");
    let git = pair.repo.git();
    assert_eq!(list_remotes(&git), ["backup", "origin"]);
    assert_eq!(push(&git).unwrap(), PushOutcome::NeedsRemote(vec!["backup".into(), "origin".into()]));
    assert!(upstream_of(&git).is_none(), "nothing was pushed before the answer");
    assert!(refused(publish(&git, "--force")).contains("is not a remote"));
    publish(&git, "backup").unwrap();
    assert_eq!(upstream_of(&git).as_deref(), Some("backup/feature"));
}

#[test]
fn push_in_a_repository_with_no_remote_says_so() {
    let repo = Repo::new();
    repo.commit("only");
    assert_eq!(refused(push(&repo.git())), "This repository has no remote.");
}

#[test]
fn a_branch_rewritten_here_needs_a_force_push_and_the_lease_replaces_the_remote_copy() {
    let pair = Pair::new();
    pair.repo.commit("second");
    assert_eq!(push(&pair.repo.git()).unwrap(), PushOutcome::Done);
    pair.repo.sh(&["commit", "-q", "--amend", "-m", "second again"]);
    assert_eq!(push(&pair.repo.git()).unwrap(), PushOutcome::Rewritten);
    force_push_with_lease(&pair.repo.git()).unwrap();
    assert_eq!(pair.head(), pair.remote_main());
}

#[test]
fn the_lease_refuses_when_somebody_pushed_since_the_last_fetch() {
    let pair = Pair::new();
    pair.repo.commit("second");
    push(&pair.repo.git()).unwrap();
    pair.repo.sh(&["commit", "-q", "--amend", "-m", "second again"]);
    pair.repo.sh_in(&pair.other, &["pull", "-q", "--ff-only"]);
    pair.elsewhere("theirs");
    let theirs = pair.remote_main();
    assert_eq!(push(&pair.repo.git()).unwrap(), PushOutcome::Rewritten);
    let message = refused(force_push_with_lease(&pair.repo.git()));
    assert!(message.starts_with("Somebody else pushed to origin since your last fetch"), "{message}");
    assert_eq!(pair.remote_main(), theirs, "their commit is still there");
}

#[test]
fn a_force_push_needs_an_upstream() {
    let pair = Pair::new();
    pair.repo.sh(&["checkout", "-q", "-b", "solo"]);
    assert!(refused(force_push_with_lease(&pair.repo.git())).contains("solo has no upstream branch"));
}

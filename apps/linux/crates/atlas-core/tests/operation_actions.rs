mod support;

use atlas_core::ActionError;
use atlas_core::operation::{OperationKind, read_operation};
use atlas_core::operation_actions::{abort_operation, abort_warning, continue_operation};
use support::Repo;

/// main and topic both change a.txt, so merging, rebasing or cherry-picking one onto the other stops on a conflict.
fn conflicting() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic change", "a.txt", "topic\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main change", "a.txt", "main\n");
    repo
}

fn resolve(repo: &Repo, text: &str) {
    repo.write("a.txt", text);
    repo.sh(&["add", "a.txt"]);
}

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn count(repo: &Repo) -> usize {
    repo.sh(&["rev-list", "--count", "HEAD"]).trim().parse().unwrap()
}

#[test]
fn a_merge_continues_once_the_file_is_resolved_and_keeps_its_message() {
    let repo = conflicting();
    repo.attempt(&["merge", "topic"]);
    assert_eq!(read_operation(&repo.git()), Some(OperationKind::Merge));
    assert_eq!(refused(continue_operation(&repo.git(), OperationKind::Merge)), "Resolve the files in conflict first.");
    assert_eq!(read_operation(&repo.git()), Some(OperationKind::Merge), "the refusal changed nothing");
    resolve(&repo, "both\n");
    continue_operation(&repo.git(), OperationKind::Merge).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert_eq!(repo.sh(&["log", "-1", "--format=%s"]).trim(), "Merge branch 'topic'");
    assert_eq!(repo.sh(&["rev-list", "--parents", "-n", "1", "HEAD"]).split_whitespace().count() - 1, 2);
}

#[test]
fn aborting_a_merge_puts_the_files_back() {
    let repo = conflicting();
    repo.attempt(&["merge", "topic"]);
    abort_operation(&repo.git(), OperationKind::Merge).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert_eq!(std::fs::read_to_string(repo.path.join("a.txt")).unwrap(), "main\n");
    assert_eq!(count(&repo), 2);
}

#[test]
fn a_rebase_continues_without_asking_for_an_editor_and_ends_on_the_new_base() {
    let repo = conflicting();
    repo.sh(&["checkout", "-q", "topic"]);
    repo.attempt(&["rebase", "main"]);
    assert_eq!(read_operation(&repo.git()), Some(OperationKind::Rebase));
    refused(continue_operation(&repo.git(), OperationKind::Rebase));
    resolve(&repo, "topic over main\n");
    // An editor that never answers: if the run waited for one it would hang here.
    continue_operation(&repo.git().with_env("GIT_EDITOR", "false"), OperationKind::Rebase).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert_eq!(repo.sh(&["log", "-1", "--format=%s"]).trim(), "topic change");
    assert_eq!(repo.sh(&["rev-parse", "HEAD~1"]), repo.sh(&["rev-parse", "main"]));
}

#[test]
fn aborting_a_rebase_brings_the_branch_back_to_where_it_was() {
    let repo = conflicting();
    repo.sh(&["checkout", "-q", "topic"]);
    let before = repo.sh(&["rev-parse", "topic"]);
    repo.attempt(&["rebase", "main"]);
    resolve(&repo, "half way\n");
    abort_operation(&repo.git(), OperationKind::Rebase).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert_eq!(repo.sh(&["rev-parse", "topic"]), before);
    assert_eq!(repo.sh(&["rev-parse", "--abbrev-ref", "HEAD"]).trim(), "topic");
}

#[test]
fn a_cherry_pick_continues_and_aborts() {
    let repo = conflicting();
    repo.attempt(&["cherry-pick", "topic"]);
    assert_eq!(read_operation(&repo.git()), Some(OperationKind::CherryPick));
    resolve(&repo, "picked\n");
    continue_operation(&repo.git(), OperationKind::CherryPick).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert_eq!(repo.sh(&["log", "-1", "--format=%s"]).trim(), "topic change");

    let again = conflicting();
    again.attempt(&["cherry-pick", "topic"]);
    abort_operation(&again.git(), OperationKind::CherryPick).unwrap();
    assert_eq!(read_operation(&again.git()), None);
    assert_eq!(count(&again), 2);
}

#[test]
fn a_revert_continues_and_aborts() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.commit_file("two", "a.txt", "two\n");
    repo.commit_file("three", "a.txt", "three\n");
    repo.attempt(&["revert", "HEAD~1"]);
    assert_eq!(read_operation(&repo.git()), Some(OperationKind::Revert));
    resolve(&repo, "reverted\n");
    continue_operation(&repo.git(), OperationKind::Revert).unwrap();
    assert_eq!(read_operation(&repo.git()), None);
    assert!(repo.sh(&["log", "-1", "--format=%s"]).starts_with("Revert \"two\""));

    let again = Repo::new();
    again.commit_file("base", "a.txt", "one\n");
    again.commit_file("two", "a.txt", "two\n");
    again.commit_file("three", "a.txt", "three\n");
    again.attempt(&["revert", "HEAD~1"]);
    abort_operation(&again.git(), OperationKind::Revert).unwrap();
    assert_eq!(read_operation(&again.git()), None);
    assert_eq!(std::fs::read_to_string(again.path.join("a.txt")).unwrap(), "three\n");
}

#[test]
fn continuing_or_aborting_with_nothing_stopped_is_git_s_own_refusal() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    assert!(matches!(continue_operation(&repo.git(), OperationKind::Merge), Err(ActionError::Git(_))));
    assert!(matches!(abort_operation(&repo.git(), OperationKind::Rebase), Err(ActionError::Git(_))));
}

#[test]
fn every_operation_has_its_own_warning() {
    let words = [OperationKind::Merge, OperationKind::Rebase, OperationKind::CherryPick, OperationKind::Revert]
        .map(abort_warning);
    for (at, text) in words.iter().enumerate() {
        assert!(text.ends_with("is thrown away."), "{text}");
        assert!(!words[..at].contains(text), "two operations share a warning");
    }
}

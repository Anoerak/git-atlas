mod support;

use std::fs;

use atlas_core::ActionError;
use atlas_core::ref_actions::RefAction;
use atlas_core::stash::parse_stashes;
use atlas_core::stash_actions::{apply_stash, drop_stash, pop_stash, reference_of};
use support::Repo;

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> String {
    match result {
        Err(ActionError::Refused(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn listed(repo: &Repo) -> Vec<(String, String)> {
    let text = repo.sh(&["stash", "list", "--format=%H%x1f%P%x1f%gd%x1f%gs%x1f%ct"]);
    parse_stashes(text.trim_end()).into_iter().map(|stash| (stash.reference, stash.hash)).collect()
}

/// A repository with one file and a stash of an edit of it.
fn stashed() -> (Repo, String) {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.write("a.txt", "stashed\n");
    repo.sh(&["stash", "push", "-m", "first"]);
    let hash = listed(&repo)[0].1.clone();
    (repo, hash)
}

#[test]
fn apply_puts_the_changes_back_and_keeps_the_stash() {
    let (repo, hash) = stashed();
    apply_stash(&repo.git(), &hash).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "stashed\n");
    assert_eq!(listed(&repo).len(), 1);
}

#[test]
fn pop_puts_the_changes_back_and_drops_the_stash() {
    let (repo, hash) = stashed();
    pop_stash(&repo.git(), &hash).unwrap();
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "stashed\n");
    assert!(listed(&repo).is_empty());
}

#[test]
fn drop_removes_only_the_stash_that_was_chosen_even_when_the_numbers_moved() {
    let (repo, first) = stashed();
    repo.write("a.txt", "second\n");
    repo.sh(&["stash", "push", "-m", "second"]);
    repo.write("a.txt", "third\n");
    repo.sh(&["stash", "push", "-m", "third"]);
    // The menu was opened when `first` was stash@{0}: it is stash@{2} now.
    assert_eq!(reference_of(&repo.git(), &first).unwrap(), "stash@{2}");
    drop_stash(&repo.git(), &first).unwrap();
    let left = listed(&repo);
    assert_eq!(left.len(), 2);
    assert!(left.iter().all(|(_, hash)| *hash != first));
}

#[test]
fn a_stash_that_is_gone_is_refused_and_nothing_else_is_touched() {
    let (repo, hash) = stashed();
    repo.sh(&["stash", "drop"]);
    repo.write("a.txt", "second\n");
    repo.sh(&["stash", "push", "-m", "another"]);
    let message = refused(drop_stash(&repo.git(), &hash));
    assert!(message.contains("not in the list any more"), "{message}");
    assert_eq!(listed(&repo).len(), 1, "the other stash stays");
    assert!(refused(pop_stash(&repo.git(), &hash)).contains("not in the list"));
}

#[test]
fn a_conflict_is_told_as_such_and_the_stash_stays() {
    let (repo, hash) = stashed();
    repo.commit_file("main moved", "a.txt", "other\n");
    let message = refused(pop_stash(&repo.git(), &hash));
    assert!(message.contains("stopped on conflicts") && message.contains("still in the list"), "{message}");
    assert_eq!(listed(&repo).len(), 1, "git keeps a stash that popped with conflicts");
}

#[test]
fn local_changes_that_would_be_overwritten_are_explained() {
    let (repo, hash) = stashed();
    repo.write("a.txt", "local edit\n");
    let message = refused(apply_stash(&repo.git(), &hash));
    assert!(message.contains("Commit or stash your local changes"), "{message}");
    assert_eq!(fs::read_to_string(repo.path.join("a.txt")).unwrap(), "local edit\n");
}

#[test]
fn the_actions_of_the_menu_run_the_same_way() {
    let (repo, hash) = stashed();
    RefAction::ApplyStash { hash: hash.clone() }.run(&repo.git()).unwrap();
    repo.sh(&["checkout", "--", "a.txt"]);
    RefAction::PopStash { hash: hash.clone() }.run(&repo.git()).unwrap();
    assert!(listed(&repo).is_empty());
    assert!(refused(RefAction::DropStash { hash }.run(&repo.git())).contains("not in the list"));
}

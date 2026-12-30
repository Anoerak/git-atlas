mod support;

use atlas_core::ActionError;
use atlas_core::pick_plan::{conflict_heading, pick_message, pick_onto, read_pick_plan};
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

/// `feature` has one commit that adds f.txt; `release` is a branch off the base that has its own commit.
fn history() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["branch", "release"]);
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_as("add the feature file", "Grace Hopper", "grace@example.com");
    repo.sh(&["checkout", "-q", "release"]);
    repo.commit_file("release work", "r.txt", "r\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo
}

#[test]
fn a_commit_goes_onto_another_branch_on_a_copy_and_the_checkout_is_not_touched() {
    let repo = history();
    let commit = rev(&repo, "feature");
    repo.write("scratch.txt", "uncommitted\n");
    let (head, release_before) = (rev(&repo, "HEAD"), rev(&repo, "release"));
    let plan = read_pick_plan(&repo.git(), &commit, "release").unwrap();
    assert!(
        plan.usable()
            && plan.supported
            && plan.conflicts.is_empty()
            && !plan.current
            && !plan.already_has
            && !plan.empty
    );
    assert_eq!(plan.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["add-the-feature-file.txt"]);
    assert_eq!(plan.target_tip, release_before);

    let said = pick_onto(&repo.git(), &commit, "release", true, false).unwrap();
    assert!(said.starts_with("Put ") && said.contains(" on release as "), "{said}");
    let now = rev(&repo, "release");
    assert_ne!(now, release_before);
    assert_eq!(rev(&repo, &format!("{now}^")), release_before, "on top of the branch");
    assert_eq!(rev(&repo, "HEAD"), head, "the branch that is checked out did not move");
    assert!(
        repo.path.join("scratch.txt").exists() && !repo.path.join("add-the-feature-file.txt").exists(),
        "the work tree is as it was"
    );
    let shown = repo.sh(&["log", "-1", "--format=%an <%ae>%n%s%n%b", &now]);
    assert!(shown.starts_with("Grace Hopper <grace@example.com>\nadd the feature file\n"), "{shown}");
    assert!(shown.contains(&format!("(cherry picked from commit {commit})")));
    assert!(repo.sh(&["reflog", "show", "release"]).contains("cherry-pick: add the feature file"));
}

#[test]
fn the_record_line_is_left_out_when_it_is_not_asked_for_and_the_branch_can_be_checked_out_after() {
    let repo = history();
    let commit = rev(&repo, "feature");
    pick_onto(&repo.git(), &commit, "release", false, true).unwrap();
    assert_eq!(repo.sh(&["symbolic-ref", "--short", "HEAD"]).trim(), "release");
    assert!(repo.path.join("add-the-feature-file.txt").exists());
    assert!(!repo.sh(&["log", "-1", "--format=%B"]).contains("cherry picked"));
    assert_eq!(pick_message("subject\n\nbody\n\n", "abc", true), "subject\n\nbody\n\n(cherry picked from commit abc)");
    assert_eq!(pick_message("subject\n", "abc", false), "subject");
}

#[test]
fn a_conflict_is_found_in_the_plan_and_nothing_is_left_half_done() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["branch", "release"]);
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("feature edit", "a.txt", "feature\n");
    repo.sh(&["checkout", "-q", "release"]);
    repo.commit_file("release edit", "a.txt", "release\n");
    repo.sh(&["checkout", "-q", "main"]);
    let (commit, release) = (rev(&repo, "feature"), rev(&repo, "release"));
    let plan = read_pick_plan(&repo.git(), &commit, "release").unwrap();
    assert!(!plan.usable());
    assert_eq!(plan.conflicts, ["a.txt"]);
    assert_eq!(plan.files[0].conflict.as_deref(), Some("changed on both sides"));
    assert_eq!(conflict_heading(1), "1 file would conflict");
    assert_eq!(conflict_heading(3), "3 files would conflict");
    let said = refused(pick_onto(&repo.git(), &commit, "release", true, false));
    assert!(said.starts_with("1 file would conflict. Check out release and cherry-pick there"), "{said}");
    assert_eq!(rev(&repo, "release"), release, "the branch did not move");
    assert!(repo.sh(&["status", "--porcelain"]).trim().is_empty());
}

#[test]
fn a_file_the_target_does_not_have_is_explained_with_the_commit_that_creates_it() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["branch", "release"]);
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("create lib", "lib.txt", "v1\n");
    repo.commit_file("edit lib", "lib.txt", "v2\n");
    repo.sh(&["checkout", "-q", "main"]);
    let plan = read_pick_plan(&repo.git(), &rev(&repo, "feature"), "release").unwrap();
    assert_eq!(plan.files[0].conflict.as_deref(), Some("edited here, missing on release"));
    let note = plan.note.expect("a note");
    assert!(
        note.starts_with("The file is created by ") && note.ends_with("which release does not have either"),
        "{note}"
    );
}

#[test]
fn a_commit_the_branch_already_has_or_the_same_change_twice_is_refused() {
    let repo = history();
    let commit = rev(&repo, "feature");
    let plan = read_pick_plan(&repo.git(), &commit, "feature").unwrap();
    assert!(plan.already_has && !plan.usable());
    assert!(refused(pick_onto(&repo.git(), &commit, "feature", true, false)).contains("already has"));
    pick_onto(&repo.git(), &commit, "release", true, false).unwrap();
    // The same change made again by hand: the result is the tree the branch already has.
    repo.sh(&["checkout", "-q", "-b", "again", "main"]);
    repo.commit_as("add the feature file", "Grace Hopper", "grace@example.com");
    let twin = rev(&repo, "again");
    let plan = read_pick_plan(&repo.git(), &twin, "release").unwrap();
    assert!(plan.empty && !plan.usable());
    assert!(refused(pick_onto(&repo.git(), &twin, "release", true, false)).contains("nothing to add"));
}

#[test]
fn the_checked_out_branch_uses_a_normal_cherry_pick_that_may_stop_on_a_conflict() {
    let repo = history();
    let commit = rev(&repo, "feature");
    repo.sh(&["checkout", "-q", "release"]);
    let plan = read_pick_plan(&repo.git(), &commit, "release").unwrap();
    assert!(plan.current && plan.usable());
    let said = pick_onto(&repo.git(), &commit, "release", true, false).unwrap();
    assert!(said.starts_with("Put ") && said.ends_with(" on release."), "{said}");
    assert!(repo.path.join("add-the-feature-file.txt").exists());
    assert!(repo.sh(&["log", "-1", "--format=%B"]).contains("(cherry picked from commit"));

    let clash = Repo::new();
    clash.commit_file("base", "a.txt", "one\n");
    clash.sh(&["checkout", "-q", "-b", "feature"]);
    clash.commit_file("feature edit", "a.txt", "feature\n");
    clash.sh(&["checkout", "-q", "main"]);
    clash.commit_file("main edit", "a.txt", "main\n");
    let stopped = refused(pick_onto(&clash.git(), &rev(&clash, "feature"), "main", true, false));
    assert!(stopped.starts_with("Cherry-pick stopped on conflicts"), "{stopped}");
}

#[test]
fn names_that_look_like_options_are_refused_before_git_is_asked() {
    let repo = history();
    assert!(refused(read_pick_plan(&repo.git(), "--output=x", "release")).contains("not a commit"));
    assert!(refused(read_pick_plan(&repo.git(), &rev(&repo, "feature"), "-x")).contains("not a commit"));
    assert!(read_pick_plan(&repo.git(), &rev(&repo, "feature"), "no-such-branch").is_err());
}

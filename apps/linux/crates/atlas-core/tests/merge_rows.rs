mod support;

use atlas_core::merge_rows::{MergeState, merge_blocked, merge_rows, merge_subtitle};
use atlas_core::read_compare::read_merge_preview;
use atlas_core::ref_actions::MergeMode;
use support::Repo;

fn shown(repo: &Repo, target: &str, mode: MergeMode) -> (Vec<(String, String)>, bool, String) {
    let preview = read_merge_preview(&repo.git(), "HEAD", target).unwrap();
    let state = MergeState::Ready(&preview);
    let rows = merge_rows(state, mode).into_iter().map(|row| (row.tone.name().to_string(), row.title)).collect();
    (rows, merge_blocked(state, mode), merge_subtitle(state).text)
}

fn text(rows: &[(String, String)], tone: &str) -> Vec<String> {
    rows.iter().filter(|(t, _)| t == tone).map(|(_, title)| title.clone()).collect()
}

/// main: base; topic: base plus two commits (t.txt, a.txt changed); main then adds m.txt.
fn diverged() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\ntwo\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic file", "t.txt", "t\n");
    repo.commit_file("topic edit", "a.txt", "one\ntwo\nthree\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main only", "m.txt", "m\n");
    repo
}

#[test]
fn a_clean_merge_of_diverged_branches_reads_as_the_dialog_shows_it() {
    let repo = diverged();
    let (rows, blocked, subtitle) = shown(&repo, "topic", MergeMode::FastForward);
    assert_eq!(text(&rows, "ok"), ["No conflicts"]);
    assert_eq!(text(&rows, "plain"), ["2 commits come in"]);
    assert_eq!(subtitle, "2 commits come in · 2 files change");
    assert!(!blocked);
}

#[test]
fn a_branch_that_is_ahead_can_be_fast_forwarded() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "next"]);
    repo.commit_file("more", "b.txt", "two\n");
    repo.sh(&["checkout", "-q", "main"]);
    let (rows, blocked, _) = shown(&repo, "next", MergeMode::FastForward);
    assert_eq!(text(&rows, "ok"), ["Can be fast-forwarded, nothing to resolve"]);
    assert!(!blocked);
}

#[test]
fn a_branch_with_nothing_new_keeps_the_button_off() {
    let repo = diverged();
    repo.sh(&["branch", "same"]);
    let (rows, blocked, subtitle) = shown(&repo, "same", MergeMode::FastForward);
    assert!(rows.is_empty(), "{rows:?}");
    assert!(blocked);
    assert_eq!(subtitle, "Already up to date. Nothing to merge.");
}

#[test]
fn conflicts_are_named_and_the_merge_can_still_be_asked_for() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "topic"]);
    repo.commit_file("topic change", "a.txt", "topic\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("main change", "a.txt", "main\n");
    let (rows, blocked, _) = shown(&repo, "topic", MergeMode::FastForward);
    assert_eq!(text(&rows, "warn"), ["1 file would conflict"]);
    assert!(rows.iter().any(|(tone, title)| tone == "plain" && title == "a.txt"));
    assert!(!blocked, "git stops on the conflicts and the Changes page resolves them");
}

#[test]
fn staged_files_block_a_merge_commit_but_not_a_fast_forward() {
    let repo = diverged();
    repo.write("loose.txt", "x\n");
    repo.sh(&["add", "loose.txt"]);
    let (rows, blocked, _) = shown(&repo, "topic", MergeMode::FastForward);
    assert_eq!(text(&rows, "warn"), ["1 staged change blocks a merge commit. Commit, stash or unstage it first."]);
    assert!(blocked);

    let ahead = Repo::new();
    ahead.commit_file("base", "a.txt", "one\n");
    ahead.sh(&["checkout", "-q", "-b", "next"]);
    ahead.commit_file("more", "b.txt", "two\n");
    ahead.sh(&["checkout", "-q", "main"]);
    ahead.write("loose.txt", "x\n");
    ahead.sh(&["add", "loose.txt"]);
    let (_, forward_blocked, _) = shown(&ahead, "next", MergeMode::FastForward);
    assert!(!forward_blocked);
    let (_, merge_blocked, _) = shown(&ahead, "next", MergeMode::NoFastForward);
    assert!(merge_blocked, "a merge commit was asked for");
}

#[test]
fn uncommitted_files_the_merge_also_changes_are_a_warning_and_other_ones_are_fine() {
    let repo = diverged();
    repo.write("a.txt", "mine\n");
    let (rows, _, _) = shown(&repo, "topic", MergeMode::FastForward);
    assert_eq!(text(&rows, "warn"), ["1 of your 1 uncommitted change is in files this merge also changes"]);

    let other = diverged();
    other.write("loose.txt", "x\n");
    let (rows, _, _) = shown(&other, "topic", MergeMode::FastForward);
    assert_eq!(text(&rows, "ok"), ["No conflicts", "Your 1 uncommitted change does not overlap with this merge"]);
    assert!(text(&rows, "warn").is_empty());
}

#[test]
fn unrelated_histories_say_why_and_the_button_stays_on_as_in_the_macos_app() {
    let repo = Repo::new();
    repo.commit_file("base", "a.txt", "one\n");
    repo.sh(&["checkout", "-q", "--orphan", "other"]);
    repo.sh(&["rm", "-rf", "-q", "."]);
    repo.commit_file("separate", "z.txt", "z\n");
    repo.sh(&["checkout", "-q", "main"]);
    let (rows, blocked, subtitle) = shown(&repo, "other", MergeMode::FastForward);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].1.contains("unrelated histories"), "{rows:?}");
    assert!(!blocked);
    assert_eq!(subtitle, "");
}

// The interactive rebase on real repositories in temporary folders: reading what is above the base, then running a plan with git.

mod support;

use atlas_core::ActionError;
use atlas_core::operation::{OperationKind, read_operation};
use atlas_core::operation_actions::{abort_operation, continue_operation};
use atlas_core::rebase_model::{CommitIndex, RebaseAction, RebaseKind, RebaseOptions, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_run::{RebaseOutcome, RebaseRun, rebase_folder, run_rebase};
use atlas_core::rebase_source::{RebaseSource, free_backup_name, read_rebase_source};
use support::Repo;

// base, then a feature branch with three commits (each adds its own file), and a main that moved on after the branch was made.
fn feature() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "base.txt", "base\n");
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Add a", "a.txt", "a\n");
    repo.commit_file("Add b", "b.txt", "b\n");
    repo.commit_file("Add c", "c.txt", "c\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("Main moves", "m.txt", "m\n");
    repo.sh(&["checkout", "-q", "feature"]);
    repo
}

// A file that main and the branch both change.
fn clash() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "base.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Feature edit", "base.txt", "feature\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("Main edit", "base.txt", "main\n");
    repo.sh(&["checkout", "-q", "feature"]);
    repo
}

struct Editor {
    source: RebaseSource,
    plan: RebasePlan,
    index: CommitIndex,
}

fn open(repo: &Repo) -> Editor {
    let source = read_rebase_source(&repo.git(), "main", RebaseOptions::default()).unwrap();
    let plan = RebasePlan::new(&source.commits, source.autosquash);
    let index = index_commits(&source.commits);
    Editor { source, plan, index }
}

fn hash_of(editor: &Editor, subject: &str) -> String {
    editor.source.commits.iter().find(|commit| commit.subject == subject).unwrap().hash.clone()
}

fn run_with(repo: &Repo, editor: &Editor, options: RebaseOptions) -> Result<RebaseOutcome, ActionError> {
    let run = RebaseRun {
        onto: repo.sh(&["rev-parse", "main"]).trim().to_string(),
        label: "main".to_string(),
        head: editor.source.head_hash.clone(),
        steps: editor.plan.steps(&editor.index),
        options,
    };
    run_rebase(&repo.git(), &run)
}

fn run(repo: &Repo, editor: &Editor) -> Result<RebaseOutcome, ActionError> {
    run_with(repo, editor, RebaseOptions { autostash: true, backup: false })
}

// The subjects above main, oldest first.
fn subjects(repo: &Repo) -> Vec<String> {
    repo.sh(&["log", "--reverse", "--format=%s", "main..HEAD"]).lines().map(str::to_string).collect()
}

fn exists(repo: &Repo, file: &str) -> bool {
    repo.path.join(file).exists()
}

fn refusal(result: Result<RebaseOutcome, ActionError>) -> String {
    match result {
        Err(error) => error.message(),
        Ok(outcome) => panic!("expected a refusal, got: {}", outcome.message),
    }
}

#[test]
fn the_source_lists_the_commits_above_the_base_newest_first() {
    let repo = feature();
    let editor = open(&repo);
    let subjects: Vec<&str> = editor.source.commits.iter().map(|commit| commit.subject.as_str()).collect();
    assert_eq!(subjects, ["Add c", "Add b", "Add a"]);
    assert_eq!(editor.source.branch, "feature");
    assert_eq!(editor.source.base.subject, "Main moves");
    assert_eq!(editor.source.head_hash, repo.sh(&["rev-parse", "HEAD"]).trim());
    assert!(editor.source.commits.iter().all(|commit| commit.kind == RebaseKind::Pick && commit.files == 1));
    assert!(editor.source.commits.iter().all(|commit| commit.additions == 1 && commit.deletions == 0));
    assert_eq!(editor.source.backup_name, "feature-before-rebase");
    assert_eq!(editor.source.upstream, None);
}

#[test]
fn the_source_marks_merges_and_commits_the_base_already_has() {
    let repo = Repo::new();
    repo.commit_file("base", "base.txt", "base\n");
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Shared change", "shared.txt", "shared\n");
    let shared = repo.sh(&["rev-parse", "HEAD"]).trim().to_string();
    repo.sh(&["checkout", "-q", "-b", "side", "main"]);
    repo.commit_file("Side work", "side.txt", "side\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.sh(&["cherry-pick", &shared]);
    repo.sh(&["checkout", "-q", "feature"]);
    repo.sh(&["merge", "-q", "--no-ff", "-m", "Merge side", "side"]);
    repo.commit_file("Own work", "own.txt", "own\n");
    let editor = open(&repo);
    let kinds: Vec<(&str, RebaseKind)> =
        editor.source.commits.iter().map(|commit| (commit.subject.as_str(), commit.kind)).collect();
    assert!(kinds.contains(&("Own work", RebaseKind::Pick)));
    assert!(kinds.contains(&("Merge side", RebaseKind::Merge)));
    assert!(kinds.contains(&("Shared change", RebaseKind::Upstream)));
    assert!(!editor.plan.actions.contains_key(&hash_of(&editor, "Merge side")));
    assert!(!editor.plan.actions.contains_key(&hash_of(&editor, "Shared change")));
}

#[test]
fn the_source_refuses_what_cannot_be_edited() {
    let repo = feature();
    let git = repo.git();
    let reason = |onto: &str| read_rebase_source(&git, onto, RebaseOptions::default()).unwrap_err().message();
    assert_eq!(reason("nowhere"), "nowhere is not a commit of this repository.");
    assert_eq!(reason("--all"), "--all is not a commit of this repository.");
    assert_eq!(reason("feature"), "feature is already at feature, so there is nothing to rebase.");
    repo.sh(&["checkout", "-q", "-b", "ahead"]);
    repo.commit_file("Ahead", "ahead.txt", "ahead\n");
    repo.sh(&["checkout", "-q", "feature"]);
    assert_eq!(reason("ahead"), "feature has no commit that ahead lacks, so there is nothing to rebase.");
    repo.sh(&["checkout", "-q", "--detach"]);
    assert_eq!(reason("main"), "Check out a branch before rebasing it.");
}

#[test]
fn the_source_reads_the_commits_the_upstream_already_has_as_pushed() {
    let repo = feature();
    let remote = repo.root.join("remote.git");
    repo.sh(&["init", "-q", "--bare", remote.to_str().unwrap()]);
    repo.sh(&["remote", "add", "origin", remote.to_str().unwrap()]);
    repo.sh(&["push", "-q", "-u", "origin", "feature"]);
    repo.commit_file("Add d", "d.txt", "d\n");
    let editor = open(&repo);
    let pushed: Vec<(&str, bool)> =
        editor.source.commits.iter().map(|commit| (commit.subject.as_str(), commit.pushed)).collect();
    assert_eq!(pushed, [("Add d", false), ("Add c", true), ("Add b", true), ("Add a", true)]);
    assert_eq!(editor.source.upstream.as_deref(), Some("origin/feature"));
}

#[test]
fn a_plain_plan_rebases_every_commit_onto_the_base() {
    let repo = feature();
    let editor = open(&repo);
    let outcome = run(&repo, &editor).unwrap();
    assert!(!outcome.stopped);
    assert_eq!(outcome.message, "Rebased 3 commits onto main.");
    assert_eq!(subjects(&repo), ["Add a", "Add b", "Add c"]);
    assert!(exists(&repo, "m.txt") && exists(&repo, "a.txt") && exists(&repo, "c.txt"));
    assert!(!rebase_folder(&repo.git()).unwrap().exists());
    assert_eq!(repo.sh(&["rev-parse", "HEAD~3"]).trim(), repo.sh(&["rev-parse", "main"]).trim());
}

#[test]
fn a_reword_writes_the_new_message_and_keeps_the_changes() {
    let repo = feature();
    let mut editor = open(&repo);
    let b = hash_of(&editor, "Add b");
    editor.plan =
        editor.plan.setting_action(RebaseAction::Reword, &b).setting_message(Some("Add the b file\n\nWith a body"), &b);
    run(&repo, &editor).unwrap();
    assert_eq!(subjects(&repo), ["Add a", "Add the b file", "Add c"]);
    assert_eq!(repo.sh(&["log", "-1", "--format=%b", "HEAD~1"]).trim(), "With a body");
    assert!(exists(&repo, "b.txt"));
}

#[test]
fn a_squash_with_a_message_melts_the_commits_into_one() {
    let repo = feature();
    let mut editor = open(&repo);
    let (a, b) = (hash_of(&editor, "Add a"), hash_of(&editor, "Add b"));
    editor.plan = editor.plan.setting_action(RebaseAction::Squash, &b).setting_message(Some("A and b together"), &a);
    let outcome = run(&repo, &editor).unwrap();
    assert_eq!(outcome.message, "Rebased 2 commits onto main.");
    assert_eq!(subjects(&repo), ["A and b together", "Add c"]);
    assert!(exists(&repo, "a.txt") && exists(&repo, "b.txt"));
}

#[test]
fn a_fixup_keeps_the_message_of_the_commit_it_melts_into() {
    let repo = feature();
    let mut editor = open(&repo);
    editor.plan = editor.plan.setting_action(RebaseAction::Fixup, &hash_of(&editor, "Add c"));
    run(&repo, &editor).unwrap();
    assert_eq!(subjects(&repo), ["Add a", "Add b"]);
    assert!(exists(&repo, "c.txt"));
}

#[test]
fn a_dropped_commit_and_its_changes_are_gone() {
    let repo = feature();
    let mut editor = open(&repo);
    editor.plan = editor.plan.setting_action(RebaseAction::Drop, &hash_of(&editor, "Add b"));
    let outcome = run(&repo, &editor).unwrap();
    assert_eq!(outcome.message, "Rebased 2 commits onto main.");
    assert_eq!(subjects(&repo), ["Add a", "Add c"]);
    assert!(!exists(&repo, "b.txt"));
}

#[test]
fn moving_a_row_changes_the_order_git_replays() {
    let repo = feature();
    let mut editor = open(&repo);
    let (a, c) = (hash_of(&editor, "Add a"), hash_of(&editor, "Add c"));
    editor.plan = editor.plan.moving(&c, Some(&a));
    run(&repo, &editor).unwrap();
    assert_eq!(subjects(&repo), ["Add a", "Add c", "Add b"]);
}

#[test]
fn an_edit_stops_for_the_person_and_continuing_finishes_and_cleans_up() {
    let repo = feature();
    let mut editor = open(&repo);
    editor.plan = editor.plan.setting_action(RebaseAction::Edit, &hash_of(&editor, "Add b"));
    let outcome = run(&repo, &editor).unwrap();
    assert!(outcome.stopped);
    assert!(outcome.message.contains("stopped to let you edit a commit"), "{}", outcome.message);
    let git = repo.git();
    assert_eq!(read_operation(&git), Some(OperationKind::Rebase));
    assert!(rebase_folder(&git).unwrap().exists(), "the helper files stay while the rebase waits");
    continue_operation(&git, OperationKind::Rebase).unwrap();
    assert_eq!(read_operation(&git), None);
    assert_eq!(subjects(&repo), ["Add a", "Add b", "Add c"]);
    assert!(!rebase_folder(&git).unwrap().exists());
}

#[test]
fn a_conflict_stops_the_rebase_and_aborting_restores_the_branch() {
    let repo = clash();
    let editor = open(&repo);
    let before = repo.sh(&["rev-parse", "HEAD"]);
    let outcome = run(&repo, &editor).unwrap();
    assert!(outcome.stopped);
    assert!(outcome.message.starts_with("Rebase stopped on conflicts."), "{}", outcome.message);
    let git = repo.git();
    assert_eq!(read_operation(&git), Some(OperationKind::Rebase));
    let again = refusal(run(&repo, &editor));
    assert_eq!(again, "A rebase is in progress. Finish or abort it first.");
    abort_operation(&git, OperationKind::Rebase).unwrap();
    assert_eq!(read_operation(&git), None);
    assert_eq!(repo.sh(&["rev-parse", "HEAD"]), before);
    assert!(!rebase_folder(&git).unwrap().exists());
}

#[test]
fn the_backup_keeps_the_old_tip_under_a_free_name() {
    let repo = feature();
    let editor = open(&repo);
    let old_tip = editor.source.head_hash.clone();
    let outcome = run_with(&repo, &editor, RebaseOptions { autostash: true, backup: true }).unwrap();
    assert!(outcome.message.ends_with("The old branch is kept as feature-before-rebase."), "{}", outcome.message);
    assert_eq!(repo.sh(&["rev-parse", "feature-before-rebase"]).trim(), old_tip);
    assert_eq!(free_backup_name(&repo.git(), "feature"), "feature-before-rebase-2");
}

#[test]
fn the_message_says_when_the_upstream_now_needs_a_force_push() {
    let repo = feature();
    let remote = repo.root.join("remote.git");
    repo.sh(&["init", "-q", "--bare", remote.to_str().unwrap()]);
    repo.sh(&["remote", "add", "origin", remote.to_str().unwrap()]);
    repo.sh(&["push", "-q", "-u", "origin", "feature"]);
    let editor = open(&repo);
    let outcome = run(&repo, &editor).unwrap();
    assert!(outcome.message.contains("needs a force push"), "{}", outcome.message);
}

#[test]
fn a_branch_that_moved_since_the_editor_opened_is_refused() {
    let repo = feature();
    let editor = open(&repo);
    repo.commit_file("Add d", "d.txt", "d\n");
    assert_eq!(refusal(run(&repo, &editor)), "feature changed since the editor opened. Close it and open it again.");
    assert_eq!(subjects(&repo), ["Add a", "Add b", "Add c", "Add d"]);
}

#[test]
fn a_plan_with_a_bad_line_is_refused_before_anything_is_touched() {
    let repo = feature();
    let editor = open(&repo);
    let git = repo.git();
    let good = RebaseRun {
        onto: repo.sh(&["rev-parse", "main"]).trim().to_string(),
        label: "main".to_string(),
        head: editor.source.head_hash.clone(),
        steps: editor.plan.steps(&editor.index),
        options: RebaseOptions { autostash: true, backup: true },
    };
    let bad = |change: fn(&mut RebaseRun)| {
        let mut run = good.clone();
        change(&mut run);
        run_rebase(&git, &run).unwrap_err().message()
    };
    assert_eq!(bad(|run| run.steps.clear()), "There is nothing to rebase.");
    assert_eq!(bad(|run| run.onto = "main".to_string()), "The rebase base is not a commit.");
    assert_eq!(bad(|run| run.steps[0].hash = "--abort".to_string()), "The plan holds a line git would not understand.");
    assert!(repo.sh(&["branch", "--list", "feature-before-rebase*"]).trim().is_empty());
    assert!(!rebase_folder(&git).unwrap().exists());
}

#[test]
fn a_rebase_that_never_starts_leaves_neither_a_backup_nor_helper_files() {
    let repo = feature();
    let editor = open(&repo);
    repo.write("a.txt", "changed and not committed\n");
    let message = refusal(run_with(&repo, &editor, RebaseOptions { autostash: false, backup: true }));
    assert!(message.contains("clean working tree"), "{message}");
    assert!(repo.sh(&["branch", "--list", "feature-before-rebase*"]).trim().is_empty());
    assert!(!rebase_folder(&repo.git()).unwrap().exists());
    assert_eq!(repo.sh(&["rev-parse", "HEAD"]).trim(), editor.source.head_hash);
}

#[test]
fn autostash_carries_uncommitted_changes_through_the_rebase() {
    let repo = feature();
    let editor = open(&repo);
    repo.write("a.txt", "changed and not committed\n");
    let outcome = run_with(&repo, &editor, RebaseOptions { autostash: true, backup: false }).unwrap();
    assert!(!outcome.stopped, "{}", outcome.message);
    assert_eq!(std::fs::read_to_string(repo.path.join("a.txt")).unwrap(), "changed and not committed\n");
    assert!(repo.sh(&["stash", "list"]).trim().is_empty());
}

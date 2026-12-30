// The conflict check on real repositories: where git would stop, and that finding out changes nothing.

mod support;

use atlas_core::rebase_check::{RebaseCheck, StepState, check_rebase};
use atlas_core::rebase_model::{CommitIndex, RebaseAction, RebaseOptions, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_rows::RowStatus;
use atlas_core::rebase_source::{RebaseSource, read_rebase_source};
use atlas_core::rebase_text::{SummaryInput, summary_tags};
use support::Repo;

struct Editor {
    source: RebaseSource,
    plan: RebasePlan,
    index: CommitIndex,
}

fn open(repo: &Repo) -> Editor {
    let source = read_rebase_source(&repo.git(), "main", RebaseOptions::default()).unwrap();
    let plan = RebasePlan::new(&source.commits, false);
    let index = index_commits(&source.commits);
    Editor { source, plan, index }
}

fn hash_of(editor: &Editor, subject: &str) -> String {
    editor.source.commits.iter().find(|commit| commit.subject == subject).unwrap().hash.clone()
}

fn check(repo: &Repo, editor: &Editor) -> RebaseCheck {
    let steps = editor.plan.steps(&editor.index);
    check_rebase(&repo.git(), &editor.source.base.hash, &steps).unwrap()
}

fn states(check: &RebaseCheck) -> Vec<StepState> {
    check.steps.iter().map(|step| step.state).collect()
}

// A branch of three commits that change files of their own, and a main that moved on.
fn clean() -> Repo {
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

// The first commit of the branch edits a file that main edited too, and a second commit follows it.
fn clash() -> Repo {
    let repo = Repo::new();
    repo.commit_file("base", "base.txt", "one\n");
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Feature edit", "base.txt", "feature\n");
    repo.commit_file("Add x", "x.txt", "x\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("Main edit", "base.txt", "main\n");
    repo.sh(&["checkout", "-q", "feature"]);
    repo
}

#[test]
fn a_plan_that_applies_cleanly_is_ok_at_every_step() {
    let repo = clean();
    let result = check(&repo, &open(&repo));
    assert!(result.supported);
    assert_eq!(result.error, None);
    assert_eq!(states(&result), [StepState::Ok; 3]);
}

#[test]
fn the_first_conflict_is_named_and_the_steps_after_it_are_unchecked() {
    let repo = clash();
    let editor = open(&repo);
    let result = check(&repo, &editor);
    assert_eq!(states(&result), [StepState::Conflict, StepState::Unchecked]);
    assert_eq!(result.steps[0].hash, hash_of(&editor, "Feature edit"));
    assert_eq!(result.steps[0].files, ["base.txt"]);
    assert!(result.steps[1].files.is_empty());
}

#[test]
fn dropping_a_commit_another_one_builds_on_makes_that_one_conflict() {
    let repo = Repo::new();
    repo.commit_file("base", "base.txt", "base\n");
    repo.sh(&["checkout", "-q", "-b", "feature"]);
    repo.commit_file("Create f", "f.txt", "one\n");
    repo.commit_file("Change f", "f.txt", "one\ntwo\n");
    repo.sh(&["checkout", "-q", "main"]);
    repo.commit_file("Main moves", "m.txt", "m\n");
    repo.sh(&["checkout", "-q", "feature"]);
    let mut editor = open(&repo);
    assert_eq!(states(&check(&repo, &editor)), [StepState::Ok; 2]);
    editor.plan = editor.plan.setting_action(RebaseAction::Drop, &hash_of(&editor, "Create f"));
    let result = check(&repo, &editor);
    assert_eq!(states(&result), [StepState::Skipped, StepState::Conflict]);
    assert_eq!(result.steps[1].files, ["f.txt"]);
}

#[test]
fn melting_commits_and_moving_rows_are_replayed_in_the_plan_order() {
    let repo = clean();
    let mut editor = open(&repo);
    let (a, b, c) = (hash_of(&editor, "Add a"), hash_of(&editor, "Add b"), hash_of(&editor, "Add c"));
    editor.plan = editor.plan.setting_action(RebaseAction::Squash, &b).moving(&c, Some(&a));
    let result = check(&repo, &editor);
    assert_eq!(states(&result), [StepState::Ok; 3]);
    let order: Vec<&str> = result.steps.iter().map(|step| step.hash.as_str()).collect();
    assert_eq!(order, [a.as_str(), c.as_str(), b.as_str()]);
}

#[test]
fn checking_changes_no_ref_no_file_and_no_branch() {
    let repo = clash();
    let editor = open(&repo);
    let refs = repo.sh(&["for-each-ref", "--format=%(refname) %(objectname)"]);
    let head = repo.sh(&["rev-parse", "HEAD"]);
    let status = repo.sh(&["status", "--porcelain"]);
    let base = std::fs::read_to_string(repo.path.join("base.txt")).unwrap();
    check(&repo, &editor);
    assert_eq!(repo.sh(&["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(repo.sh(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.sh(&["status", "--porcelain"]), status);
    assert_eq!(std::fs::read_to_string(repo.path.join("base.txt")).unwrap(), base);
    assert!(!repo.path.join(".git/rebase-merge").exists());
}

#[test]
fn the_rows_and_the_tags_show_where_the_rebase_would_stop() {
    let repo = clash();
    let editor = open(&repo);
    let result = check(&repo, &editor);
    let rows = editor.plan.rows(&editor.index, Some(&result), "main");
    // Newest first: "Add x" was not checked, "Feature edit" conflicts.
    assert_eq!(rows[0].status, RowStatus::None);
    assert_eq!(rows[1].status, RowStatus::Warn);
    assert!(rows[1].warn);
    assert_eq!(rows[1].note.as_deref(), Some("Would conflict in base.txt"));
    let steps = editor.plan.steps(&editor.index);
    let input = SummaryInput {
        summary: editor.plan.summary(&editor.index),
        check: Some(&result),
        checking: false,
        steps: &steps,
        index: &editor.index,
        pushed: 0,
        upstream: None,
        edited: true,
    };
    let texts: Vec<String> = summary_tags(&input).into_iter().map(|tag| tag.text).collect();
    assert_eq!(texts, ["Would stop at Feature edit: base.txt"]);
}

#[test]
fn a_clean_check_marks_every_row_and_says_no_conflicts_are_expected() {
    let repo = clean();
    let editor = open(&repo);
    let result = check(&repo, &editor);
    let rows = editor.plan.rows(&editor.index, Some(&result), "main");
    assert!(rows.iter().all(|row| row.status == RowStatus::Ok && !row.warn));
    let steps = editor.plan.steps(&editor.index);
    let input = SummaryInput {
        summary: editor.plan.summary(&editor.index),
        check: Some(&result),
        checking: false,
        steps: &steps,
        index: &editor.index,
        pushed: 0,
        upstream: None,
        edited: true,
    };
    let texts: Vec<String> = summary_tags(&input).into_iter().map(|tag| tag.text).collect();
    assert_eq!(texts, ["No conflicts expected"]);
}

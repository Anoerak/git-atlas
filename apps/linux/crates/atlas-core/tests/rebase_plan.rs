// The rules of the plan, on commits made up for the purpose. The extension's code is compared against these rules in rebase_parity.rs.

use atlas_core::rebase_model::{PlanStep, RebaseAction, RebaseCommit, RebaseKind, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_todo::{build_todo, shell_quote};

fn commit(hash: &str, subject: &str, kind: RebaseKind) -> RebaseCommit {
    RebaseCommit {
        hash: hash.to_string(),
        subject: subject.to_string(),
        body: String::new(),
        author_name: String::new(),
        author_email: String::new(),
        author_time: 0,
        avatar: String::new(),
        kind,
        pushed: false,
        files: 0,
        additions: 0,
        deletions: 0,
    }
}

// Newest first, as the editor lists them.
fn three() -> Vec<RebaseCommit> {
    vec![
        commit("c", "third", RebaseKind::Pick),
        commit("b", "second", RebaseKind::Pick),
        commit("a", "first", RebaseKind::Pick),
    ]
}

fn names(order: &[String]) -> Vec<&str> {
    order.iter().map(String::as_str).collect()
}

#[test]
fn the_editor_starts_from_a_pick_for_every_commit_git_replays() {
    let commits = vec![commit("b", "second", RebaseKind::Pick), commit("a", "first", RebaseKind::Merge)];
    let plan = RebasePlan::new(&commits, false);
    assert_eq!(plan.actions.len(), 1);
    assert_eq!(plan.actions["b"], RebaseAction::Pick);
    assert_eq!(plan.replay_order(), ["b"]);
}

#[test]
fn rows_git_does_not_replay_keep_their_place_in_the_order() {
    let commits = vec![
        commit("c", "third", RebaseKind::Pick),
        commit("m", "merge", RebaseKind::Merge),
        commit("a", "first", RebaseKind::Pick),
    ];
    let plan = RebasePlan::new(&commits, false);
    assert_eq!(names(&plan.order), ["c", "m", "a"]);
    assert_eq!(plan.replay_order(), ["a", "c"]);
}

#[test]
fn a_message_is_trimmed_and_a_blank_one_takes_the_edit_back() {
    let plan = RebasePlan::new(&three(), false).setting_message(Some("  New text \n"), "b");
    assert_eq!(plan.messages["b"], "New text");
    let plan = plan.setting_message(Some("  \n"), "b");
    assert!(plan.messages.is_empty());
    assert_eq!(plan.setting_message(None, "b"), plan);
}

#[test]
fn an_action_is_set_only_on_a_commit_that_is_replayed() {
    let commits = vec![commit("m", "merge", RebaseKind::Merge), commit("a", "first", RebaseKind::Pick)];
    let plan = RebasePlan::new(&commits, false);
    assert_eq!(plan.setting_action(RebaseAction::Drop, "m"), plan);
    assert_eq!(plan.setting_action(RebaseAction::Drop, "a").actions["a"], RebaseAction::Drop);
}

#[test]
fn a_row_moves_above_another_or_to_the_bottom_and_unknown_places_change_nothing() {
    let plan = RebasePlan::new(&three(), false);
    assert_eq!(names(&plan.moving("a", Some("c")).order), ["a", "c", "b"]);
    assert_eq!(names(&plan.moving("c", None).order), ["b", "a", "c"]);
    assert_eq!(plan.moving("b", Some("b")), plan);
    assert_eq!(plan.moving("b", Some("nope")), plan);
    assert_eq!(plan.moving("nope", Some("a")), plan);
}

#[test]
fn autosquash_puts_a_fixup_right_after_the_commit_it_names() {
    let commits = vec![
        commit("f", "fixup! first", RebaseKind::Pick),
        commit("b", "second", RebaseKind::Pick),
        commit("a", "first", RebaseKind::Pick),
    ];
    let plan = RebasePlan::new(&commits, true);
    assert_eq!(names(&plan.order), ["b", "f", "a"]);
    assert_eq!(plan.actions["f"], RebaseAction::Fixup);
    assert_eq!(plan.replay_order(), ["a", "f", "b"]);
}

#[test]
fn a_fixup_that_names_nothing_stays_where_it_is() {
    let commits =
        vec![commit("f", "squash! nothing like it", RebaseKind::Pick), commit("a", "first", RebaseKind::Pick)];
    let plan = RebasePlan::new(&commits, true);
    assert_eq!(plan, RebasePlan::new(&commits, false));
}

#[test]
fn a_plan_that_cannot_start_says_why() {
    let commits = three();
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false);
    assert_eq!(plan.problem(&index), None);
    let melting = plan.setting_action(RebaseAction::Squash, "a");
    assert_eq!(melting.problem(&index).as_deref(), Some("first has no commit below it to melt into."));
    let dropped = ["a", "b", "c"].iter().fold(plan, |plan, hash| plan.setting_action(RebaseAction::Drop, hash));
    assert_eq!(
        dropped.problem(&index).as_deref(),
        Some("Every commit is dropped, so nothing would be left on the branch.")
    );
}

#[test]
fn the_summary_counts_the_result_and_what_melts_or_goes() {
    let commits = three();
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false)
        .setting_action(RebaseAction::Squash, "b")
        .setting_action(RebaseAction::Drop, "c");
    let summary = plan.summary(&index);
    assert_eq!((summary.total, summary.result, summary.squashed, summary.dropped), (3, 1, 1, 1));
    let reworded =
        RebasePlan::new(&commits, false).setting_action(RebaseAction::Reword, "b").setting_message(Some("Better"), "b");
    assert_eq!(reworded.summary(&index).reworded, 1);
}

#[test]
fn a_reword_to_the_same_text_is_no_edit() {
    let commits = three();
    let index = index_commits(&commits);
    let plan =
        RebasePlan::new(&commits, false).setting_action(RebaseAction::Reword, "b").setting_message(Some("second"), "b");
    assert_eq!(plan.steps(&index)[1].message, None);
}

fn step(hash: &str, action: RebaseAction, message: Option<&str>) -> PlanStep {
    PlanStep { hash: hash.to_string(), action, message: message.map(str::to_string) }
}

#[test]
fn the_todo_amends_a_written_message_after_its_commit_and_melts_the_rest_with_fixup() {
    let steps = [
        step("a", RebaseAction::Pick, Some("One text\n\nWith a body  \n")),
        step("b", RebaseAction::Squash, None),
        step("c", RebaseAction::Edit, None),
        step("d", RebaseAction::Drop, None),
    ];
    let todo = build_todo(&steps, "/dir", "git");
    assert_eq!(
        todo.text,
        "pick a\nfixup b\nexec 'git' commit --amend --allow-empty -F '/dir/message-1.txt'\nedit c\ndrop d\n"
    );
    assert_eq!(todo.files.len(), 1);
    assert_eq!(todo.files[0].name, "message-1.txt");
    assert_eq!(todo.files[0].text, "One text\n\nWith a body\n");
}

#[test]
fn a_squash_without_a_written_message_keeps_git_combining_both() {
    let steps = [step("a", RebaseAction::Pick, None), step("b", RebaseAction::Squash, None)];
    assert_eq!(build_todo(&steps, "/dir", "git").text, "pick a\nsquash b\n");
}

#[test]
fn a_path_with_a_quote_survives_the_shell() {
    assert_eq!(shell_quote("/tmp/it's here"), "'/tmp/it'\\''s here'");
    assert_eq!(shell_quote("C:\\dir"), "'C:/dir'");
}

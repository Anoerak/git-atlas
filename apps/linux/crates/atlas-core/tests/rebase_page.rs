// What the page of the editor draws, on made-up commits: the actions and their keys, the message split, the rows, the headline and
// the tags. The extension's code is compared against these in rebase_parity.rs.

use atlas_core::rebase_actions::{ACTION_LIST, action_for_key, action_info};
use atlas_core::rebase_check::{RebaseCheck, StepCheck, StepState};
use atlas_core::rebase_message::{MessageParts, compose_message, split_message};
use atlas_core::rebase_model::{CommitIndex, PlanStep, RebaseAction, RebaseCommit, RebaseKind, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_rows::{RowKind, RowStatus};
use atlas_core::rebase_text::{SummaryInput, Tone, headline, summary_tags};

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

// Newest first.
fn four() -> Vec<RebaseCommit> {
    vec![
        commit("d", "fourth", RebaseKind::Pick),
        commit("m", "merge", RebaseKind::Merge),
        commit("b", "second", RebaseKind::Pick),
        commit("a", "first", RebaseKind::Pick),
    ]
}

fn tags(plan: &RebasePlan, index: &CommitIndex, check: Option<&RebaseCheck>, checking: bool) -> Vec<(Tone, String)> {
    let steps = plan.steps(index);
    let input = SummaryInput {
        summary: plan.summary(index),
        check,
        checking,
        steps: &steps,
        index,
        pushed: 0,
        upstream: None,
        edited: true,
    };
    summary_tags(&input).into_iter().map(|tag| (tag.tone, tag.text)).collect()
}

#[test]
fn every_action_has_a_label_a_hint_and_its_own_key() {
    assert_eq!(ACTION_LIST.len(), RebaseAction::ALL.len());
    for action in RebaseAction::ALL {
        let info = action_info(action);
        assert_eq!(info.action, action);
        assert!(!info.label.is_empty() && !info.hint.is_empty());
        assert_eq!(action_for_key(info.key), Some(action));
        assert_eq!(action_for_key(info.key.to_ascii_lowercase()), Some(action));
    }
    assert_eq!(action_for_key('x'), None);
    assert_eq!(ACTION_LIST.last().map(|info| info.action), Some(RebaseAction::Drop));
}

#[test]
fn a_message_splits_into_subject_and_description_and_composes_back() {
    assert_eq!(
        split_message("Subject\n\nBody line\nmore\n"),
        MessageParts { subject: "Subject".into(), description: "Body line\nmore".into() }
    );
    assert_eq!(split_message("  "), MessageParts::default());
    let only_body = MessageParts { subject: "  ".into(), description: "Only a body".into() };
    assert_eq!(compose_message(&only_body, "Old"), "Old\n\nOnly a body");
    let only_subject = MessageParts { subject: "New".into(), description: String::new() };
    assert_eq!(compose_message(&only_subject, "Old"), "New");
}

#[test]
fn a_row_for_a_commit_git_does_not_replay_is_locked_and_says_why() {
    let commits = four();
    let index = index_commits(&commits);
    let rows = RebasePlan::new(&commits, false).rows(&index, None, "main");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[1].kind, RowKind::Locked);
    assert_eq!(rows[1].action, None);
    assert_eq!(
        rows[1].note.as_deref(),
        Some("Not replayed: the branch is rebuilt on main, so this merge is not needed")
    );
    let upstream = vec![commit("u", "already there", RebaseKind::Upstream), commit("a", "first", RebaseKind::Pick)];
    let rows = RebasePlan::new(&upstream, false).rows(&index_commits(&upstream), None, "main");
    assert_eq!(rows[0].note.as_deref(), Some("Not replayed: main already has this change"));
}

#[test]
fn a_squash_joins_its_row_to_the_one_below_and_says_where_it_went() {
    let commits = four();
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false)
        .setting_action(RebaseAction::Squash, "b")
        .setting_message(Some("Both together"), "a");
    let rows = plan.rows(&index, None, "main");
    // Newest first: fourth, merge, second (melts into first), first (holds the result).
    assert!(rows[2].join_down && !rows[2].join_up);
    assert!(rows[3].join_up && !rows[3].join_down);
    assert_eq!(rows[2].note.as_deref(), Some("Squashed into first"));
    assert_eq!(rows[3].note.as_deref(), Some("Result of 2 commits"));
    assert_eq!(rows[3].subject, "Both together");
    assert!(rows[3].edited && !rows[2].edited);
    let fixup = RebasePlan::new(&commits, false).setting_action(RebaseAction::Fixup, "b").rows(&index, None, "main");
    assert_eq!(fixup[2].note.as_deref(), Some("Melted into first"));
}

#[test]
fn a_conflict_note_names_two_files_and_counts_the_rest() {
    let commits = four();
    let index = index_commits(&commits);
    let files = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let check = |names: &[&str]| RebaseCheck {
        supported: true,
        steps: vec![StepCheck { hash: "a".into(), state: StepState::Conflict, files: files(names) }],
        error: None,
    };
    let plan = RebasePlan::new(&commits, false);
    let note = |names: &[&str]| plan.rows(&index, Some(&check(names)), "main")[3].note.clone();
    assert_eq!(note(&["x"]).as_deref(), Some("Would conflict in x"));
    assert_eq!(note(&["x", "y"]).as_deref(), Some("Would conflict in x, y"));
    assert_eq!(note(&["x", "y", "z", "w"]).as_deref(), Some("Would conflict in x, y and 2 more"));
    assert_eq!(plan.rows(&index, Some(&check(&["x"])), "main")[3].status, RowStatus::Warn);
}

#[test]
fn the_headline_counts_the_commits_and_what_they_become() {
    let commits = four();
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false);
    assert_eq!(headline(&plan.summary(&index)), "3 commits");
    let squashed = plan.setting_action(RebaseAction::Squash, "b");
    assert_eq!(headline(&squashed.summary(&index)), "3 commits become 2");
    let one = RebasePlan::new(&commits[3..], false);
    assert_eq!(headline(&one.summary(&index_commits(&commits[3..]))), "1 commit");
}

#[test]
fn the_tags_follow_the_state_of_the_check() {
    let commits = four();
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false);
    let neutral = |text: &str| (Tone::Neutral, text.to_string());
    assert_eq!(tags(&plan, &index, None, true), [neutral("Checking for conflicts")]);
    assert_eq!(tags(&plan, &index, None, false), []);
    let unsupported = RebaseCheck { supported: false, steps: vec![], error: None };
    assert_eq!(
        tags(&plan, &index, Some(&unsupported), false),
        [neutral("This version of git cannot check for conflicts")]
    );
    let failed = RebaseCheck { supported: true, steps: vec![], error: Some("it failed".into()) };
    assert_eq!(tags(&plan, &index, Some(&failed), false), [(Tone::Warn, "it failed".to_string())]);
    let fine = RebaseCheck { supported: true, steps: vec![], error: None };
    assert_eq!(tags(&plan, &index, Some(&fine), false), [neutral("No conflicts expected")]);
}

#[test]
fn the_tags_count_squashes_rewords_drops_stops_and_pushed_commits() {
    let mut commits = four();
    commits[3].pushed = true;
    let index = index_commits(&commits);
    let plan = RebasePlan::new(&commits, false)
        .setting_action(RebaseAction::Squash, "b")
        .setting_action(RebaseAction::Reword, "d")
        .setting_message(Some("Better"), "d")
        .setting_action(RebaseAction::Edit, "a");
    let steps: Vec<PlanStep> = plan.steps(&index);
    let input = SummaryInput {
        summary: plan.summary(&index),
        check: None,
        checking: false,
        steps: &steps,
        index: &index,
        pushed: 2,
        upstream: Some("origin/feature"),
        edited: true,
    };
    let texts: Vec<String> = summary_tags(&input).into_iter().map(|tag| tag.text).collect();
    assert_eq!(texts, ["1 squashed", "1 reworded", "1 stop to edit", "2 are already on origin"]);
}

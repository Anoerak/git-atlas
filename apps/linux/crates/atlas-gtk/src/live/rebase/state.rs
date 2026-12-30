//! What the editor holds while it is open: the plan, the last check and the options. No widgets, so that it can be tested.

use atlas_core::rebase_check::RebaseCheck;
use atlas_core::rebase_model::{CommitIndex, RebaseAction, RebaseOptions, index_commits};
use atlas_core::rebase_plan::RebasePlan;
use atlas_core::rebase_rows::RowModel;
use atlas_core::rebase_run::RebaseRun;
use atlas_core::rebase_source::RebaseSource;
use atlas_core::rebase_text::{SummaryInput, SummaryTag, headline, summary_tags};

/// What the person did to the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Edit {
    Action(String, RebaseAction),
    /// The whole new message, or none to take the edit back.
    Message(String, Option<String>),
    /// A row put above another, or at the bottom when there is none.
    Move(String, Option<String>),
    /// A row one place towards the newest commit (`up`) or the oldest.
    Step(String, bool),
}

pub(super) struct State {
    pub source: RebaseSource,
    pub index: CommitIndex,
    pub plan: RebasePlan,
    initial: RebasePlan,
    pub check: Option<RebaseCheck>,
    pub checking: bool,
    pub options: RebaseOptions,
}

/// The target as a sentence names it: a commit id is long, seven characters are enough, a branch or a tag stays as it is.
pub(super) fn display_label(label: &str) -> String {
    let id = label.len() >= 40 && label.bytes().all(|byte| byte.is_ascii_hexdigit());
    if id { label[..7].to_string() } else { label.to_string() }
}

impl State {
    pub fn new(source: RebaseSource) -> Self {
        let plan = RebasePlan::new(&source.commits, source.autosquash);
        let index = index_commits(&source.commits);
        let options = source.options;
        Self { source, index, initial: plan.clone(), plan, check: None, checking: false, options }
    }

    pub fn edited(&self) -> bool {
        self.plan != self.initial
    }

    /// Whether the plan changed.
    pub fn apply(&mut self, edit: &Edit) -> bool {
        let next = match edit {
            Edit::Action(hash, action) => self.plan.setting_action(*action, hash),
            Edit::Message(hash, text) => self.plan.setting_message(text.as_deref(), hash),
            Edit::Move(hash, before) => self.plan.moving(hash, before.as_deref()),
            Edit::Step(hash, up) => {
                let order = &self.plan.order;
                let Some(at) = order.iter().position(|row| row == hash) else { return false };
                let before = if *up {
                    match at.checked_sub(1) {
                        Some(above) => Some(order[above].clone()),
                        None => return false,
                    }
                } else if at + 1 < order.len() {
                    order.get(at + 2).cloned()
                } else {
                    return false;
                };
                self.plan.moving(hash, before.as_deref())
            }
        };
        let changed = next != self.plan;
        self.plan = next;
        changed
    }

    pub fn rows(&self) -> Vec<RowModel> {
        self.plan.rows(&self.index, self.check.as_ref(), &self.source.label)
    }

    pub fn headline(&self) -> String {
        headline(&self.plan.summary(&self.index))
    }

    pub fn tags(&self) -> Vec<SummaryTag> {
        let steps = self.plan.steps(&self.index);
        summary_tags(&SummaryInput {
            summary: self.plan.summary(&self.index),
            check: self.check.as_ref(),
            checking: self.checking,
            steps: &steps,
            index: &self.index,
            pushed: self.source.commits.iter().filter(|commit| commit.pushed).count(),
            upstream: self.source.upstream.as_deref(),
            edited: self.edited(),
        })
    }

    /// The reason the plan cannot start, or none.
    pub fn problem(&self) -> Option<String> {
        self.plan.problem(&self.index)
    }

    pub fn run(&self) -> RebaseRun {
        RebaseRun {
            onto: self.source.base.hash.clone(),
            label: self.source.label.clone(),
            head: self.source.head_hash.clone(),
            steps: self.plan.steps(&self.index),
            options: self.options,
        }
    }
}

#[cfg(test)]
mod tests {
    use atlas_core::rebase_model::{RebaseCommit, RebaseKind};

    use super::*;

    fn commit(hash: &str, subject: &str, pushed: bool) -> RebaseCommit {
        RebaseCommit {
            hash: hash.to_string(),
            subject: subject.to_string(),
            body: String::new(),
            author_name: String::new(),
            author_email: String::new(),
            author_time: 0,
            avatar: String::new(),
            kind: RebaseKind::Pick,
            pushed,
            files: 1,
            additions: 1,
            deletions: 0,
        }
    }

    // Newest first: c, b, a.
    fn state() -> State {
        let commits = vec![commit("c", "third", false), commit("b", "second", true), commit("a", "first", true)];
        let source = RebaseSource {
            branch: "feature".into(),
            head_hash: "c".repeat(40),
            label: "main".into(),
            base: commit(&"0".repeat(40), "base", false),
            commits,
            upstream: Some("origin/feature".into()),
            stashable: 0,
            untracked: 0,
            autosquash: false,
            options: RebaseOptions { autostash: true, backup: false },
            backup_name: "feature-before-rebase".into(),
        };
        State::new(source)
    }

    fn order(state: &State) -> Vec<&str> {
        state.plan.order.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_new_editor_has_no_edit_and_starts_from_the_options_of_the_source() {
        let state = state();
        assert!(!state.edited());
        assert_eq!(state.options, RebaseOptions { autostash: true, backup: false });
        assert_eq!(state.problem(), None);
        assert_eq!(state.headline(), "3 commits");
    }

    #[test]
    fn an_edit_reports_whether_the_plan_changed() {
        let mut state = state();
        assert!(!state.apply(&Edit::Action("b".into(), RebaseAction::Pick)));
        assert!(state.apply(&Edit::Action("b".into(), RebaseAction::Drop)));
        assert!(state.edited());
        assert!(!state.apply(&Edit::Action("b".into(), RebaseAction::Drop)));
        assert!(state.apply(&Edit::Action("b".into(), RebaseAction::Pick)));
        assert!(!state.edited());
    }

    #[test]
    fn a_step_moves_a_row_one_place_and_stops_at_the_ends() {
        let mut state = state();
        assert!(!state.apply(&Edit::Step("c".into(), true)));
        assert!(state.apply(&Edit::Step("c".into(), false)));
        assert_eq!(order(&state), ["b", "c", "a"]);
        assert!(state.apply(&Edit::Step("c".into(), false)));
        assert_eq!(order(&state), ["b", "a", "c"]);
        assert!(!state.apply(&Edit::Step("c".into(), false)));
        assert!(state.apply(&Edit::Step("c".into(), true)));
        assert_eq!(order(&state), ["b", "c", "a"]);
        assert!(!state.apply(&Edit::Step("nope".into(), true)));
    }

    #[test]
    fn a_move_puts_a_row_above_another_or_at_the_bottom() {
        let mut state = state();
        assert!(state.apply(&Edit::Move("a".into(), Some("c".into()))));
        assert_eq!(order(&state), ["a", "c", "b"]);
        assert!(state.apply(&Edit::Move("a".into(), None)));
        assert_eq!(order(&state), ["c", "b", "a"]);
    }

    #[test]
    fn a_message_is_kept_and_taken_back() {
        let mut state = state();
        assert!(state.apply(&Edit::Message("b".into(), Some("Better".into()))));
        assert_eq!(state.plan.messages["b"], "Better");
        assert!(state.apply(&Edit::Message("b".into(), None)));
        assert!(!state.edited());
    }

    #[test]
    fn a_plan_that_drops_everything_has_a_problem_and_no_start() {
        let mut state = state();
        for hash in ["a", "b", "c"] {
            state.apply(&Edit::Action(hash.into(), RebaseAction::Drop));
        }
        assert_eq!(
            state.problem().as_deref(),
            Some("Every commit is dropped, so nothing would be left on the branch.")
        );
    }

    #[test]
    fn the_run_carries_the_base_the_tip_the_steps_and_the_options() {
        let mut state = state();
        state.apply(&Edit::Action("b".into(), RebaseAction::Squash));
        state.options.backup = true;
        let run = state.run();
        assert_eq!(run.onto, "0".repeat(40));
        assert_eq!(run.head, "c".repeat(40));
        assert_eq!(run.label, "main");
        assert!(run.options.backup);
        let steps: Vec<(&str, RebaseAction)> = run.steps.iter().map(|step| (step.hash.as_str(), step.action)).collect();
        assert_eq!(steps, [("a", RebaseAction::Pick), ("b", RebaseAction::Squash), ("c", RebaseAction::Pick)]);
    }

    #[test]
    fn the_tags_say_so_until_the_plan_changes_and_name_the_pushed_commits() {
        let mut state = state();
        let texts = |state: &State| state.tags().into_iter().map(|tag| tag.text).collect::<Vec<_>>();
        assert_eq!(texts(&state), ["No change to the plan yet", "2 are already on origin"]);
        state.apply(&Edit::Action("c".into(), RebaseAction::Drop));
        assert_eq!(texts(&state), ["1 dropped", "2 are already on origin"]);
        state.checking = true;
        assert_eq!(texts(&state), ["1 dropped", "Checking for conflicts", "2 are already on origin"]);
    }

    #[test]
    fn a_commit_id_is_shortened_in_the_sentence_and_a_name_is_not() {
        let id = "c0b07c9b98837f19c2db54962090f4a6d4d0752a";
        assert_eq!(display_label(id), "c0b07c9");
        assert_eq!(display_label("main"), "main");
        assert_eq!(display_label("deadbeef"), "deadbeef");
        assert_eq!(
            display_label("release/2026-12-30-the-quick-brown-fox-jumps"),
            "release/2026-12-30-the-quick-brown-fox-jumps"
        );
    }
}

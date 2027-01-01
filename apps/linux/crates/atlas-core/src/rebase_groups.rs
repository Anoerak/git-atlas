//! What a plan comes to: the commits of the result with the commits melted into them, the steps git is given, the reason a plan cannot
//! start and the counts the summary shows. Port of rebase-groups.swift.

use std::collections::HashMap;

use crate::rebase_model::{CommitIndex, PlanStep, RebaseAction, message_of};
use crate::rebase_plan::RebasePlan;
use crate::text::tl;
use crate::tlf;

/// A commit of the result with the commits melted into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanGroup {
    pub head: String,
    pub action: RebaseAction,
    pub members: Vec<String>,
    /// The message the user wrote for the result, or None when git keeps the original or combines them itself.
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanSummary {
    pub total: usize,
    pub result: usize,
    pub squashed: usize,
    pub reworded: usize,
    pub dropped: usize,
    pub edits: usize,
}

impl RebasePlan {
    fn effective_message(&self, index: &CommitIndex, head: &str, members: usize) -> Option<String> {
        let text = self.messages.get(head)?;
        let commit = index.get(head)?;
        if members > 0 {
            return Some(text.clone());
        }
        (self.actions.get(head) == Some(&RebaseAction::Reword) && *text != message_of(commit)).then(|| text.clone())
    }

    /// Dropped rows are left out; a row that melts into a commit below it joins that commit's group.
    pub fn groups(&self, index: &CommitIndex) -> Vec<PlanGroup> {
        let mut result: Vec<PlanGroup> = Vec::new();
        for hash in self.replay_order() {
            let action = self.actions[&hash];
            if action == RebaseAction::Drop {
                continue;
            }
            match result.last_mut() {
                Some(last) if action.melts() => last.members.push(hash),
                _ => result.push(PlanGroup { head: hash, action, members: Vec::new(), message: None }),
            }
        }
        for group in &mut result {
            group.message = self.effective_message(index, &group.head, group.members.len());
        }
        result
    }

    pub fn steps(&self, index: &CommitIndex) -> Vec<PlanStep> {
        let mut message: HashMap<String, Option<String>> = HashMap::new();
        for group in self.groups(index) {
            message.entry(group.head).or_insert(group.message);
        }
        self.replay_order()
            .into_iter()
            .map(|hash| PlanStep { action: self.actions[&hash], message: message.get(&hash).cloned().flatten(), hash })
            .collect()
    }

    /// The reason the plan cannot start, or None.
    pub fn problem(&self, index: &CommitIndex) -> Option<String> {
        let steps = self.steps(index);
        if steps.is_empty() {
            return Some(tl("There is nothing to rebase."));
        }
        let Some(first) = steps.iter().find(|step| step.action != RebaseAction::Drop) else {
            return Some(tl("Every commit is dropped, so nothing would be left on the branch."));
        };
        first.action.melts().then(|| {
            let name = index.get(&first.hash).map_or(first.hash.as_str(), |commit| commit.subject.as_str());
            tlf!("{name} has no commit below it to melt into.", name = name)
        })
    }

    pub fn summary(&self, index: &CommitIndex) -> PlanSummary {
        let groups = self.groups(index);
        let steps = self.steps(index);
        let count = |action: RebaseAction| steps.iter().filter(|step| step.action == action).count();
        PlanSummary {
            total: steps.len(),
            result: groups.len(),
            squashed: groups.iter().map(|group| group.members.len()).sum(),
            reworded: groups.iter().filter(|group| group.message.is_some() && group.members.is_empty()).count(),
            dropped: count(RebaseAction::Drop),
            edits: count(RebaseAction::Edit),
        }
    }
}

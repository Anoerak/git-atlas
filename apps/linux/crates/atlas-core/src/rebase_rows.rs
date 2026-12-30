//! What one line of the editor shows, worked out from the plan so the page only has to draw it. Port of rebase-rows.swift.

use std::collections::HashMap;
use std::iter::once;

use crate::commit::short_hash;
use crate::rebase_check::{RebaseCheck, StepCheck, StepState};
use crate::rebase_groups::PlanGroup;
use crate::rebase_message::split_message;
use crate::rebase_model::{CommitIndex, RebaseAction, RebaseKind};
use crate::rebase_plan::RebasePlan;
use crate::{tlf, tlnf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Step,
    /// A row git does not replay.
    Locked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStatus {
    Ok,
    Warn,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowModel {
    pub hash: String,
    pub kind: RowKind,
    pub action: Option<RebaseAction>,
    pub subject: String,
    /// The message was rewritten, by a reword or by the result of a squash.
    pub edited: bool,
    /// The line under the subject, or none for the commit's own file counts.
    pub note: Option<String>,
    pub warn: bool,
    pub status: RowStatus,
    /// The lane joins this row to its neighbour: a squash melts a commit into the one below it.
    pub join_up: bool,
    pub join_down: bool,
}

/// The first two files and how many more there are.
pub(crate) fn files_list(files: &[String]) -> String {
    let shown = files.iter().take(2).cloned().collect::<Vec<_>>().join(", ");
    match files.len().saturating_sub(2) {
        0 => shown,
        more => tlf!("{list} and {count} more", list = shown, count = more),
    }
}

fn conflict_note(files: &[String]) -> String {
    tlf!("Would conflict in {files}", files = files_list(files))
}

fn step_note(
    hash: &str,
    group: Option<&&PlanGroup>,
    owner: &HashMap<&str, &PlanGroup>,
    index: &CommitIndex,
    action: RebaseAction,
) -> Option<String> {
    if let Some(owning) = owner.get(hash).filter(|owning| owning.head != hash) {
        let subject =
            index.get(&owning.head).map_or_else(|| short_hash(&owning.head).to_string(), |c| c.subject.clone());
        return Some(if action == RebaseAction::Fixup {
            tlf!("Melted into {subject}", subject = subject)
        } else {
            tlf!("Squashed into {subject}", subject = subject)
        });
    }
    let members = group.map_or(0, |group| group.members.len());
    (members > 0).then(|| tlnf!("Result of {count} commit", "Result of {count} commits", members + 1))
}

impl RebasePlan {
    pub fn rows(&self, index: &CommitIndex, check: Option<&RebaseCheck>, onto_label: &str) -> Vec<RowModel> {
        let all = self.groups(index);
        let mut by_head: HashMap<&str, &PlanGroup> = HashMap::new();
        let mut owner: HashMap<&str, &PlanGroup> = HashMap::new();
        for group in &all {
            by_head.entry(group.head.as_str()).or_insert(group);
            for hash in once(&group.head).chain(&group.members) {
                owner.insert(hash.as_str(), group);
            }
        }
        let checks: HashMap<&str, &StepCheck> =
            check.map(|check| check.steps.iter().map(|step| (step.hash.as_str(), step)).collect()).unwrap_or_default();

        let mut rows: Vec<RowModel> = Vec::new();
        for hash in &self.order {
            let Some(commit) = index.get(hash) else { continue };
            let Some(&action) = self.actions.get(hash) else {
                let note = if commit.kind == RebaseKind::Merge {
                    tlf!(
                        "Not replayed: the branch is rebuilt on {onto}, so this merge is not needed",
                        onto = onto_label
                    )
                } else {
                    tlf!("Not replayed: {onto} already has this change", onto = onto_label)
                };
                rows.push(RowModel {
                    hash: hash.clone(),
                    kind: RowKind::Locked,
                    action: None,
                    subject: commit.subject.clone(),
                    edited: false,
                    note: Some(note),
                    warn: false,
                    status: RowStatus::None,
                    join_up: false,
                    join_down: false,
                });
                continue;
            };
            let group = by_head.get(hash.as_str());
            let message = group.and_then(|group| group.message.as_ref());
            let trial = checks.get(hash.as_str());
            let conflict = trial.is_some_and(|trial| trial.state == StepState::Conflict);
            let status = match trial.map(|trial| trial.state) {
                Some(StepState::Conflict) => RowStatus::Warn,
                Some(StepState::Ok) => RowStatus::Ok,
                _ => RowStatus::None,
            };
            let note = match trial {
                Some(trial) if conflict => Some(conflict_note(&trial.files)),
                _ => step_note(hash, group, &owner, index, action),
            };
            rows.push(RowModel {
                hash: hash.clone(),
                kind: RowKind::Step,
                action: Some(action),
                subject: message.map_or_else(|| commit.subject.clone(), |text| split_message(text).subject),
                edited: message.is_some(),
                note,
                warn: conflict,
                status,
                join_up: false,
                join_down: action.melts(),
            });
        }
        for at in 1..rows.len() {
            rows[at].join_up = rows[at - 1].join_down;
        }
        rows
    }
}

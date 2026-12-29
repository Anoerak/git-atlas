//! Undo the newest move of HEAD, put the checked-out branch back to an entry the reflog remembers, and the questions that go with them.
//! Port of applyUndo, planRestore and restore of history-actions.swift.

use crate::action_error::ActionError;
use crate::action_support::{explain_local_changes, guard_no_operation, require_branch};
use crate::commit::short_hash;
use crate::git::Git;
use crate::reflog::{UndoMode, UndoPlan};

/// Undoes the newest move of HEAD. The reflog is the only record it relies on. Returns a note when the branch it went back to is gone.
pub fn apply_undo(git: &Git, plan: &UndoPlan) -> Result<Option<String>, ActionError> {
    guard_no_operation(git)?;
    let mut note = None;
    explain_local_changes(|| match plan.mode {
        UndoMode::Soft | UndoMode::Keep => {
            git.run(&["reset", &format!("--{}", plan.mode.name()), &plan.hash, "--"]).map(drop)
        }
        UndoMode::Checkout => match plan
            .branch
            .as_deref()
            .filter(|branch| git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")]).is_some())
        {
            Some(branch) => git.run(&["checkout", branch, "--"]).map(drop),
            None => {
                git.run(&["checkout", "--detach", &plan.hash, "--"])?;
                if let Some(branch) = &plan.branch {
                    note =
                        Some(format!("{branch} no longer exists, so HEAD is detached at {}.", short_hash(&plan.hash)));
                }
                Ok(())
            }
        },
    })?;
    Ok(note)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePlan {
    pub branch: String,
    pub hash: String,
    /// Commits that leave the branch.
    pub leaving: usize,
}

impl RestorePlan {
    pub fn question(&self) -> String {
        format!("Put {} back to {}?", self.branch, short_hash(&self.hash))
    }

    pub fn detail(&self) -> String {
        let moves = match self.leaving {
            0 => format!("{} moves forward to {}.", self.branch, short_hash(&self.hash)),
            1 => format!("1 commit leaves {} and stays in the reflog for a while.", self.branch),
            n => format!("{n} commits leave {} and stay in the reflog for a while.", self.branch),
        };
        format!(
            "{moves} Files are put back too. Uncommitted changes are kept, and if they would be overwritten git stops and nothing changes."
        )
    }
}

/// What putting the checked-out branch back to a commit the reflog remembers would do, for the question.
pub fn plan_restore(git: &Git, hash: &str) -> Result<RestorePlan, ActionError> {
    guard_no_operation(git)?;
    let branch = require_branch(git, "restoring it")?;
    let range = format!("{hash}..HEAD");
    let leaving =
        git.probe(&["rev-list", "--count", &range, "--"]).and_then(|text| text.trim().parse().ok()).unwrap_or(0);
    Ok(RestorePlan { branch, hash: hash.to_string(), leaving })
}

pub fn restore(git: &Git, hash: &str) -> Result<(), ActionError> {
    explain_local_changes(|| git.run(&["reset", "--keep", hash, "--"]).map(drop))
}

/// The question before an undo.
pub fn undo_question(plan: &UndoPlan) -> (String, String) {
    (format!("{}?", plan.title), plan.detail.clone())
}

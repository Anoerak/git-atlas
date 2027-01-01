//! Undo the newest move of HEAD, put the checked-out branch back to an entry the reflog remembers, and the questions that go with them.
//! Port of applyUndo, planRestore and restore of history-actions.swift.

use crate::action_error::ActionError;
use crate::action_support::{explain_local_changes, guard_no_operation, require_branch};
use crate::commit::short_hash;
use crate::git::Git;
use crate::reflog::{UndoMode, UndoPlan};
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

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
                    note = Some(tlf!(
                        "{branch} no longer exists, so HEAD is detached at {commit}.",
                        branch = branch,
                        commit = short_hash(&plan.hash)
                    ));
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
        tlf!("Put {branch} back to {commit}?", branch = self.branch, commit = short_hash(&self.hash))
    }

    pub fn detail(&self) -> String {
        let moves = match self.leaving {
            0 => tlf!("{branch} moves forward to {commit}.", branch = self.branch, commit = short_hash(&self.hash)),
            n => tlnf!(
                "{count} commit leaves {branch} and stays in the reflog for a while.",
                "{count} commits leave {branch} and stay in the reflog for a while.",
                n,
                branch = self.branch
            ),
        };
        let files = tl(
            "Files are put back too. Uncommitted changes are kept, and if they would be overwritten git stops and nothing changes.",
        );
        format!("{moves} {files}")
    }
}

/// What putting the checked-out branch back to a commit the reflog remembers would do, for the question.
pub fn plan_restore(git: &Git, hash: &str) -> Result<RestorePlan, ActionError> {
    guard_no_operation(git)?;
    let branch = require_branch(git, n_("Check out a branch before restoring it."))?;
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
    (tlf!("{action}?", action = plan.title), plan.detail.clone())
}

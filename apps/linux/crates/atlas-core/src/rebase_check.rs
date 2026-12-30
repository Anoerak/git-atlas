//! Where git would stop, found without touching the work tree, the index or any ref. Port of rebase-check.swift.

use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::pick_plan::{parent_info, try_pick};
use crate::rebase_model::{PlanStep, RebaseAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Ok,
    Conflict,
    /// Follows the first conflict: git would have stopped before it.
    Unchecked,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCheck {
    pub hash: String,
    pub state: StepState,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseCheck {
    /// False when git is older than 2.40, which cannot try a replay without a checkout.
    pub supported: bool,
    pub steps: Vec<StepCheck>,
    pub error: Option<String>,
}

/// The commits made while checking are never reachable from a ref, so git collects them later.
const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "Git Atlas"),
    ("GIT_AUTHOR_EMAIL", "atlas@localhost"),
    ("GIT_COMMITTER_NAME", "Git Atlas"),
    ("GIT_COMMITTER_EMAIL", "atlas@localhost"),
];

fn commit_tree(git: &Git, tree: &str, parent: &str) -> Result<String, GitError> {
    let options = RunOptions {
        env: IDENTITY.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect(),
        ..RunOptions::default()
    };
    git.run_with(&["commit-tree", tree, "-p", parent, "-m", "git-atlas rebase check"], options)
        .map(|text| text.trim().to_string())
}

/// Replays the plan on a copy the way git would, one commit at a time with `merge-tree`, and says where it would stop.
pub fn check_rebase(git: &Git, onto: &str, steps: &[PlanStep]) -> Result<RebaseCheck, GitError> {
    let mut done: Vec<StepCheck> = Vec::new();
    let mut tip = onto.to_string();
    // The parent of the commit built last, which a squash keeps.
    let mut tip_parent: Option<String> = None;
    let mut stopped = false;
    let mut error: Option<String> = None;

    for step in steps {
        let step_check = |state, files| StepCheck { hash: step.hash.clone(), state, files };
        if step.action == RebaseAction::Drop {
            done.push(step_check(StepState::Skipped, Vec::new()));
            continue;
        }
        if stopped {
            done.push(step_check(StepState::Unchecked, Vec::new()));
            continue;
        }
        let (parent, _) = parent_info(git, &step.hash)?;
        let trial = try_pick(git, &parent, &tip, &step.hash);
        if !trial.supported {
            return Ok(RebaseCheck { supported: false, steps: Vec::new(), error: None });
        }
        let tree = match (&trial.error, trial.conflicts.is_empty(), &trial.tree) {
            (None, true, Some(tree)) => tree.clone(),
            _ => {
                stopped = true;
                let state = if trial.error.is_some() { StepState::Unchecked } else { StepState::Conflict };
                error = trial.error;
                done.push(step_check(state, trial.conflicts));
                continue;
            }
        };
        done.push(step_check(StepState::Ok, Vec::new()));
        let melting = step.action.melts() && tip_parent.is_some();
        let base = match (&tip_parent, melting) {
            (Some(parent), true) => parent.clone(),
            _ => tip.clone(),
        };
        if !melting {
            tip_parent = Some(tip.clone());
        }
        tip = commit_tree(git, &tree, &base)?;
    }
    Ok(RebaseCheck { supported: true, steps: done, error })
}

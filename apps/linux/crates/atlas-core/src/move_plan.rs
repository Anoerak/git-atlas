//! Moving a local branch to a commit: what it would do, worked out without touching anything, and the move. Port of the Move folder of
//! the macOS Kit. The checked-out branch is moved with a fast-forward merge, so it can only go forward; any other branch is moved by
//! rewriting its ref, and the old position stays in the reflog.

use crate::action_error::ActionError;
use crate::action_support::{MOVE_STOPPED, current_branch, guard_conflicts, network};
use crate::commit::short_hash;
use crate::git::Git;
use crate::git_error::GitError;
use crate::status::read_parsed_status;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

/// How many commits a plan lists by name; it counts all of them.
pub const PLAN_LIST: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Same,
    Forward,
    Back,
    Diverged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanCommit {
    pub hash: String,
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveUpstream {
    pub name: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovePlan {
    pub branch: String,
    pub current: bool,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub kind: MoveKind,
    pub adds: Vec<PlanCommit>,
    pub add_count: usize,
    pub leaves: Vec<PlanCommit>,
    pub leave_count: usize,
    pub upstream: Option<MoveUpstream>,
    pub uncommitted: usize,
}

fn listed(git: &Git, range: &str) -> Result<(Vec<PlanCommit>, usize), GitError> {
    let max = format!("--max-count={PLAN_LIST}");
    let (text, count) = std::thread::scope(|scope| {
        let count = scope.spawn(|| git.run(&["rev-list", "--count", range, "--"]));
        let text = git.run(&["log", "--format=%H%x1f%s", &max, range, "--"]);
        (text, count.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    });
    let commits = text?
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (hash, subject) = line.split_once('\u{1f}').unwrap_or((line, ""));
            PlanCommit { hash: hash.to_string(), subject: subject.to_string() }
        })
        .collect();
    Ok((commits, count?.trim().parse().unwrap_or(0)))
}

/// What moving from `from` to `to` is, given how many commits it adds and how many leave.
pub fn kind_of(from: &str, to: &str, adds: usize, leaves: usize) -> MoveKind {
    if from == to {
        MoveKind::Same
    } else if leaves == 0 {
        MoveKind::Forward
    } else if adds == 0 {
        MoveKind::Back
    } else {
        MoveKind::Diverged
    }
}

fn upstream_of(git: &Git, branch: &str) -> Option<MoveUpstream> {
    let reference =
        git.probe(&["for-each-ref", "--format=%(upstream)", &format!("refs/heads/{branch}")])?.trim().to_string();
    if reference.is_empty() {
        return None;
    }
    let hash = git.probe(&["rev-parse", "--verify", "-q", &reference])?.trim().to_string();
    if hash.is_empty() {
        return None;
    }
    Some(MoveUpstream { name: reference.strip_prefix("refs/remotes/").unwrap_or(&reference).to_string(), hash })
}

fn bad_name(name: &str) -> bool {
    name.is_empty() || name.starts_with('-') || name.chars().any(char::is_control)
}

/// What moving `branch` to `to` would do, read without touching anything.
pub fn read_move_plan(git: &Git, branch: &str, to: &str) -> Result<MovePlan, ActionError> {
    if bad_name(branch) || bad_name(to) {
        return Err(ActionError::refused(tl("That is not a branch and a commit.")));
    }
    let from = git.run(&["rev-parse", "--verify", &format!("refs/heads/{branch}")])?.trim().to_string();
    let target = git.run(&["rev-parse", "--verify", &format!("{to}^{{commit}}")])?.trim().to_string();
    let (added, left) = (listed(git, &format!("{from}..{target}"))?, listed(git, &format!("{target}..{from}"))?);
    let subject = git.run(&["show", "-s", "--format=%s", &target, "--"])?.trim().to_string();
    let state = read_parsed_status(git)?;
    Ok(MovePlan {
        branch: branch.to_string(),
        current: current_branch(git).as_deref() == Some(branch),
        kind: kind_of(&from, &target, added.1, left.1),
        from,
        to: target,
        subject,
        adds: added.0,
        add_count: added.1,
        leaves: left.0,
        leave_count: left.1,
        upstream: upstream_of(git, branch),
        uncommitted: state.staged.len() + state.changed.len() + state.untracked.len() + state.conflicted.len(),
    })
}

/// The checked-out branch is moved with a merge, so it can only go forward; anything else is a reset.
pub fn is_blocked(plan: &MovePlan) -> bool {
    plan.kind == MoveKind::Same || (plan.current && plan.kind != MoveKind::Forward)
}

/// Moves a local branch to a commit. The dialog has shown what changes and asked; this only refuses what cannot be done safely.
pub fn move_branch(git: &Git, branch: &str, hash: &str) -> Result<String, ActionError> {
    let plan = read_move_plan(git, branch, hash)?;
    if plan.kind == MoveKind::Same {
        return Err(ActionError::refused(tlf!(
            "{branch} is already at {commit}.",
            branch = branch,
            commit = short_hash(&plan.to)
        )));
    }
    if is_blocked(&plan) {
        return Err(ActionError::refused(tlf!(
            "{branch} is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.",
            branch = branch
        )));
    }
    if plan.current {
        guard_conflicts(MOVE_STOPPED, || git.run_with(&["merge", "--ff-only", &plan.to, "--"], network()))?;
    } else {
        let note = format!("Git Atlas: move {branch} to {}", short_hash(&plan.to));
        git.run(&["update-ref", "-m", &note, &format!("refs/heads/{branch}"), &plan.to, &plan.from])?;
    }
    Ok(tlf!("Moved {branch} to {commit}.", branch = branch, commit = short_hash(&plan.to)))
}

fn no_longer_on_it(count: usize) -> String {
    tlnf!("{count} commit would no longer be on it", "{count} commits would no longer be on it", count)
}

pub fn move_title(plan: &MovePlan) -> String {
    tlf!("Move {branch} to {commit}", branch = plan.branch, commit = short_hash(&plan.to))
}

/// The line that says whether the move is safe: `ok` is true for a fast-forward.
pub fn move_headline(plan: &MovePlan) -> (bool, String, String) {
    match plan.kind {
        MoveKind::Forward => (true, tl("Fast-forward"), tl("the branch only moves ahead")),
        MoveKind::Back => (false, tl("Moves the branch back"), no_longer_on_it(plan.leave_count)),
        MoveKind::Diverged => (false, tl("Not a fast-forward"), no_longer_on_it(plan.leave_count)),
        MoveKind::Same => (false, tl("The branch is already here"), String::new()),
    }
}

pub fn move_checkout_row(plan: &MovePlan) -> String {
    if !plan.current {
        tl("Not checked out here, so your working tree is not touched")
    } else if plan.kind == MoveKind::Forward {
        tl(
            "The branch is checked out, so your files are updated. Uncommitted changes are kept, and git stops if they are in the way.",
        )
    } else {
        tl(
            "The branch is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.",
        )
    }
}

pub fn move_upstream_row(plan: &MovePlan) -> Option<String> {
    let upstream = plan.upstream.as_ref()?;
    let commit = short_hash(&upstream.hash);
    Some(if plan.kind == MoveKind::Forward && upstream.hash == plan.from {
        tlnf!(
            "{branch} stays at {commit}, the branch will be {count} ahead of it",
            "{branch} stays at {commit}, the branch will be {count} ahead of it",
            plan.add_count,
            branch = upstream.name,
            commit = commit
        )
    } else {
        tlf!("{branch} stays at {commit}", branch = upstream.name, commit = commit)
    })
}

pub fn move_list_heading(plan: &MovePlan) -> String {
    if plan.kind == MoveKind::Forward {
        tlnf!("{count} commit is added to the branch", "{count} commits are added to the branch", plan.add_count)
    } else {
        tlnf!(
            "{count} commit would leave the branch, and stay in the reflog for a while",
            "{count} commits would leave the branch, and stay in the reflog for a while",
            plan.leave_count
        )
    }
}

pub fn move_old_position_note(plan: &MovePlan) -> String {
    tlf!("The old position, {commit}, stays in the branch reflog.", commit = short_hash(&plan.from))
}

pub fn move_confirm_label(plan: &MovePlan) -> &'static str {
    if plan.kind == MoveKind::Forward { n_("Move branch") } else { n_("Move branch anyway") }
}

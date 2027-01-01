//! Putting one commit on another branch without checking it out. The result is built as a tree on a copy with `git merge-tree`,
//! committed on top of the branch, and the branch ref is moved to it: nothing in the work tree or the index is touched. When the target
//! is the branch that is checked out, a normal cherry-pick does the work. Port of the Pick folder of the macOS Kit.

use crate::action_error::ActionError;
use crate::action_support::{CHERRY_PICK_STOPPED, current_branch, guard_conflicts, guard_no_operation, network};
use crate::commit::short_hash;
use crate::diff_files::{empty_tree, read_diff_files};
use crate::git::{Git, RunOptions};
use crate::git_error::GitError;
use crate::read_compare::parse_conflicts;
use crate::status::{ChangeStatus, read_parsed_status};
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

/// What `git merge-tree` exits with when it does not know `--merge-base`, which git older than 2.40 does not.
const NO_MERGE_BASE: i32 = 129;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickFile {
    pub path: String,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    /// Why the file cannot be applied; none when it applies cleanly.
    pub conflict: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickPlan {
    /// False when git is older than 2.40, which cannot build the result without a checkout.
    pub supported: bool,
    pub conflicts: Vec<String>,
    pub error: Option<String>,
    pub tree: Option<String>,
    pub hash: String,
    pub subject: String,
    pub message: String,
    pub merge: bool,
    pub target: String,
    pub target_tip: String,
    /// The target is the checked-out branch, so a normal cherry-pick does the work.
    pub current: bool,
    pub already_has: bool,
    /// The result would be the tree the branch already has: the same change was put there before.
    pub empty: bool,
    /// Conflicted files first.
    pub files: Vec<PickFile>,
    pub note: Option<String>,
    pub uncommitted: usize,
}

impl PickPlan {
    /// Whether the dialog can offer the pick: nothing is blocking it.
    pub fn usable(&self) -> bool {
        !self.already_has
            && !(self.empty && !self.current)
            && (self.current || (self.supported && self.error.is_none() && self.conflicts.is_empty()))
    }
}

pub(crate) struct Trial {
    pub supported: bool,
    pub conflicts: Vec<String>,
    pub error: Option<String>,
    pub tree: Option<String>,
}

fn is_ancestor(git: &Git, hash: &str, of: &str) -> bool {
    git.probe(&["merge-base", "--is-ancestor", hash, of]).is_some()
}

/// The parent the commit is applied against (the empty tree for a root commit) and whether it is a merge.
pub(crate) fn parent_info(git: &Git, hash: &str) -> Result<(String, bool), GitError> {
    let line = git.run(&["rev-list", "--parents", "-n", "1", hash, "--"])?;
    let parents: Vec<&str> = line.split_whitespace().skip(1).collect();
    let parent = match parents.first() {
        Some(first) => (*first).to_string(),
        None => empty_tree(git)?,
    };
    Ok((parent, parents.len() > 1))
}

/// Builds the result of the pick as a tree object without touching the index, the work tree or any ref.
pub(crate) fn try_pick(git: &Git, parent: &str, target: &str, hash: &str) -> Trial {
    let base = format!("--merge-base={parent}");
    let done = |tree: Option<String>, conflicts: Vec<String>, error: Option<String>, supported: bool| Trial {
        supported,
        conflicts,
        error,
        tree,
    };
    match git.run(&["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", &base, target, hash]) {
        Ok(output) => {
            let tree = output.split('\0').next().unwrap_or("").trim().to_string();
            done((!tree.is_empty()).then_some(tree), vec![], None, true)
        }
        Err(error) if error.code == Some(NO_MERGE_BASE) => done(None, vec![], None, false),
        Err(error) => match (error.code, parse_conflicts(&error.stdout)) {
            (Some(1), Some(conflicts)) => done(None, conflicts, None, true),
            _ => {
                let mut text = error.message();
                for prefix in ["fatal: ", "merge-tree: "] {
                    if let Some(rest) = text.strip_prefix(prefix) {
                        text = rest.to_string();
                    }
                }
                done(None, vec![], Some(text.trim().to_string()), true)
            }
        },
    }
}

// The reason that names a file the target does not have yet, which `creator_note` then explains.
fn missing_on(target: &str) -> String {
    tlf!("edited here, missing on {target}", target = target)
}

fn reason_for(git: &Git, path: &str, target: &str, deleted_here: bool) -> String {
    if deleted_here {
        return tlf!("deleted here, changed on {target}", target = target);
    }
    if git.probe(&["cat-file", "-e", &format!("{target}:{path}")]).is_none() {
        missing_on(target)
    } else {
        tl("changed on both sides")
    }
}

/// When a file is missing on the target, the commit that creates it is usually the one that has to go first.
fn creator_note(git: &Git, hash: &str, target: &str, path: &str) -> Option<String> {
    let creator = git.probe(&["log", "-1", "--diff-filter=A", "--format=%H", hash, "--", path])?.trim().to_string();
    if creator.is_empty() || creator == hash || is_ancestor(git, &creator, target) {
        return None;
    }
    Some(tlf!(
        "The file is created by {commit}, which {target} does not have either",
        commit = short_hash(&creator),
        target = target
    ))
}

fn bad_name(name: &str) -> bool {
    name.is_empty() || name.starts_with('-') || name.chars().any(char::is_control)
}

/// What putting `hash` on the local branch `target` would do, worked out on a copy.
pub fn read_pick_plan(git: &Git, hash: &str, target: &str) -> Result<PickPlan, ActionError> {
    if bad_name(hash) || bad_name(target) {
        return Err(ActionError::refused(tl("That is not a commit and a branch.")));
    }
    let message = git.run(&["show", "-s", "--format=%B", hash, "--"])?;
    let subject = git.run(&["show", "-s", "--format=%s", hash, "--"])?.trim().to_string();
    let target_tip = git.run(&["rev-parse", "--verify", &format!("refs/heads/{target}")])?.trim().to_string();
    let (parent, merge) = parent_info(git, hash)?;
    let already_has = is_ancestor(git, hash, target);
    let changes = read_diff_files(git, &[&parent, hash])?;
    let trial = if already_has {
        Trial { supported: true, conflicts: vec![], error: None, tree: None }
    } else {
        try_pick(git, &parent, target, hash)
    };
    let empty = match &trial.tree {
        Some(tree) => *tree == git.run(&["rev-parse", &format!("{target_tip}^{{tree}}")])?.trim(),
        None => false,
    };
    let mut files: Vec<PickFile> = changes
        .iter()
        .map(|change| PickFile {
            path: change.path.clone(),
            additions: change.additions,
            deletions: change.deletions,
            conflict: trial
                .conflicts
                .contains(&change.path)
                .then(|| reason_for(git, &change.path, target, change.status == ChangeStatus::D)),
        })
        .collect();
    files.sort_by_key(|file| file.conflict.is_none());
    let missing = missing_on(target);
    let note = files
        .iter()
        .find(|file| file.conflict.as_deref() == Some(missing.as_str()))
        .and_then(|file| creator_note(git, hash, target, &file.path));
    let state = read_parsed_status(git)?;
    Ok(PickPlan {
        supported: trial.supported,
        conflicts: trial.conflicts,
        error: trial.error,
        tree: trial.tree,
        hash: hash.to_string(),
        subject,
        message,
        merge,
        target: target.to_string(),
        target_tip,
        current: current_branch(git).as_deref() == Some(target),
        already_has,
        empty,
        files,
        note,
        uncommitted: state.staged.len() + state.changed.len() + state.untracked.len() + state.conflicted.len(),
    })
}

/// The message the new commit gets: the original one, and the line `git cherry-pick -x` adds.
pub fn pick_message(message: &str, hash: &str, record: bool) -> String {
    let body = message.trim_end();
    if record { format!("{body}\n\n(cherry picked from commit {hash})") } else { body.to_string() }
}

/// The author of the original commit, so the copy keeps its name and date; the committer is whoever does this.
fn author_env(git: &Git, hash: &str) -> Result<Vec<(String, String)>, GitError> {
    let text = git.run(&["show", "-s", "--format=%an%x1f%ae%x1f%aI", hash, "--"])?;
    let parts: Vec<&str> = text.trim_end_matches('\n').split('\u{1f}').collect();
    let part = |index: usize| parts.get(index).copied().unwrap_or("").to_string();
    Ok(vec![
        ("GIT_AUTHOR_NAME".into(), part(0)),
        ("GIT_AUTHOR_EMAIL".into(), part(1)),
        ("GIT_AUTHOR_DATE".into(), part(2)),
    ])
}

pub fn conflict_heading(count: usize) -> String {
    tlnf!("{count} file would conflict", "{count} files would conflict", count)
}

pub const NO_MERGE_TREE_NOTE: &str =
    n_("This version of git cannot build the result without a checkout. Check the branch out and cherry-pick there.");
pub const PICK_SAFE_NOTE: &str = n_("Built on a copy: your working tree and the checked out branch are not touched.");
pub const PICK_CURRENT_NOTE: &str = n_("The target is the checked-out branch, so git applies it in your working tree.");

pub fn conflict_explain(target: &str) -> String {
    tlf!(
        "Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out {target} and cherry-pick there.",
        target = target
    )
}

pub fn advance_text(plan: &PickPlan, remote: Option<&str>) -> String {
    let moves =
        tlf!("{target} moves from {tip} to a new commit.", target = plan.target, tip = short_hash(&plan.target_tip));
    match remote {
        Some(remote) => format!("{moves} {}", tlf!("{remote} stays where it is.", remote = remote)),
        None => moves,
    }
}

pub fn stay_hint(uncommitted: usize) -> String {
    if uncommitted > 0 {
        tl("Nothing is checked out, so your uncommitted changes are not in the way.")
    } else {
        tl("Nothing is checked out.")
    }
}

pub fn checkout_hint(uncommitted: usize) -> String {
    if uncommitted > 0 {
        tlnf!(
            "You will need to commit or stash your {count} uncommitted change first.",
            "You will need to commit or stash your {count} uncommitted changes first.",
            uncommitted
        )
    } else {
        tl("The branch is checked out when it is done.")
    }
}

pub fn pick_title(plan: &PickPlan) -> String {
    tlf!("Cherry-pick {commit} onto {branch}", commit = short_hash(&plan.hash), branch = plan.target)
}

/// Puts a commit on another branch without checking it out. The dialog has shown the plan and asked; this refuses what cannot be done.
pub fn pick_onto(git: &Git, hash: &str, target: &str, record: bool, checkout: bool) -> Result<String, ActionError> {
    let plan = read_pick_plan(git, hash, target)?;
    if plan.already_has {
        return Err(ActionError::refused(tlf!(
            "{branch} already has {commit}.",
            branch = target,
            commit = short_hash(hash)
        )));
    }
    if plan.empty && !plan.current {
        return Err(ActionError::refused(tlf!(
            "{target} already has this change, so there is nothing to add.",
            target = target
        )));
    }
    if plan.current {
        guard_no_operation(git)?;
        let mut args = vec!["cherry-pick"];
        if record {
            args.push("-x");
        }
        if plan.merge {
            args.extend(["-m", "1"]);
        }
        args.push(hash);
        guard_conflicts(CHERRY_PICK_STOPPED, || git.run_with(&args, network()))?;
        return Ok(tlf!("Put {commit} on {branch}.", commit = short_hash(hash), branch = target));
    }
    if !plan.supported {
        return Err(ActionError::refused(tl(NO_MERGE_TREE_NOTE)));
    }
    if let Some(error) = &plan.error {
        return Err(ActionError::refused(error.clone()));
    }
    if !plan.conflicts.is_empty() {
        return Err(ActionError::refused(tlnf!(
            "{count} file would conflict. Check out {target} and cherry-pick there.",
            "{count} files would conflict. Check out {target} and cherry-pick there.",
            plan.conflicts.len(),
            target = target
        )));
    }
    let (parent, _) = parent_info(git, hash)?;
    let base = format!("--merge-base={parent}");
    let made = git.run(&["merge-tree", "--write-tree", "--no-messages", &base, target, hash])?;
    let tree = made.lines().next().unwrap_or("").trim().to_string();
    let options = RunOptions {
        stdin: Some(format!("{}\n", pick_message(&plan.message, hash, record)).into_bytes()),
        env: author_env(git, hash)?,
        ..RunOptions::default()
    };
    let created = git.run_with(&["commit-tree", &tree, "-p", &plan.target_tip, "-F", "-"], options)?.trim().to_string();
    git.run(&[
        "update-ref",
        "-m",
        &format!("cherry-pick: {}", plan.subject),
        &format!("refs/heads/{target}"),
        &created,
        &plan.target_tip,
    ])?;
    let done = tlf!(
        "Put {commit} on {branch} as {copy}.",
        commit = short_hash(hash),
        branch = target,
        copy = short_hash(&created)
    );
    if !checkout {
        return Ok(done);
    }
    match git.run(&["checkout", target, "--"]) {
        Ok(_) => Ok(done),
        Err(error) => Ok(tlf!("{done} It could not be checked out: {error}", done = done, error = error.message())),
    }
}

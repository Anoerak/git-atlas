//! Port of ref-actions.swift and history-actions.swift: checkout, a new branch or tag, deleting one, merge, cherry-pick, revert and
//! reset. The history actions stop at once when a merge, rebase, cherry-pick or revert is half done, and a run that stops on conflicts
//! is told as such, the operation being left for the person to continue or abort.

use crate::action_error::ActionError;
use crate::action_support::{explain_local_changes, guard_conflicts, guard_no_operation, network, require_branch};
use crate::git::Git;
use crate::remote_actions::list_remotes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckoutKind {
    Branch,
    /// A remote branch such as `origin/topic`: it becomes a local branch that follows it.
    Remote,
    Tag,
    Commit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetMode {
    Soft,
    Mixed,
    Hard,
}

impl ResetMode {
    pub fn flag(self) -> &'static str {
        match self {
            Self::Soft => "--soft",
            Self::Mixed => "--mixed",
            Self::Hard => "--hard",
        }
    }
}

// "origin/main" is the remote "origin" and the branch "main"; the longest remote name wins, as a remote's own name may contain a slash.
fn split_remote_ref(git: &Git, reference: &str) -> Option<(String, String)> {
    let mut remotes = list_remotes(git);
    remotes.sort_by_key(|name| std::cmp::Reverse(name.len()));
    remotes.into_iter().find_map(|remote| reference.strip_prefix(&format!("{remote}/")).map(|branch| (remote.clone(), branch.to_string())))
}

pub fn checkout(git: &Git, target: &str, kind: CheckoutKind) -> Result<(), ActionError> {
    let remote_branch = match kind {
        CheckoutKind::Remote => Some(split_remote_ref(git, target).ok_or_else(|| ActionError::refused(format!("{target} is not a remote branch.")))?.1),
        _ => None,
    };
    explain_local_changes(|| match (kind, remote_branch) {
        (CheckoutKind::Remote, Some(branch)) => {
            let exists = git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")]).is_some();
            // The local name is given, because `checkout --track origin/x` takes everything after the first slash as the name, which is
            // wrong for a remote called "team/origin".
            if exists { git.run(&["checkout", &branch, "--"]) } else { git.run(&["checkout", "-b", &branch, "--track", target, "--"]) }.map(drop)
        }
        (CheckoutKind::Branch, _) => git.run(&["checkout", target, "--"]).map(drop),
        _ => git.run(&["checkout", "--detach", target, "--"]).map(drop),
    })
}

/// What is wrong with a name for a new branch; None when it is fine.
pub fn branch_name_error(git: &Git, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("Enter a name.".into());
    }
    git.probe(&["check-ref-format", "--branch", name]).is_none().then(|| format!("\"{name}\" is not a valid branch name."))
}

pub fn tag_name_error(git: &Git, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("Enter a name.".into());
    }
    git.probe(&["check-ref-format", &format!("refs/tags/{name}")]).is_none().then(|| format!("\"{name}\" is not a valid tag name."))
}

/// Makes the branch at `from` and switches to it.
pub fn create_branch(git: &Git, name: &str, from: &str) -> Result<(), ActionError> {
    if let Some(why) = branch_name_error(git, name) {
        return Err(ActionError::refused(why));
    }
    explain_local_changes(|| git.run(&["checkout", "-b", name.trim(), from, "--"]).map(drop))
}

/// A lightweight tag is a name; with a message it is annotated and keeps the author and the date.
pub fn create_tag(git: &Git, name: &str, at: &str, message: Option<&str>) -> Result<(), ActionError> {
    if let Some(why) = tag_name_error(git, name) {
        return Err(ActionError::refused(why));
    }
    let name = name.trim();
    match message.map(str::trim).filter(|text| !text.is_empty()) {
        Some(text) => git.run(&["tag", "-a", name, "-m", text, at]),
        None => git.run(&["tag", name, at]),
    }?;
    Ok(())
}

/// How many commits of a branch are on no other branch, tag or remote branch: what deleting it would leave only in the reflog.
pub fn unmerged_commits(git: &Git, branch: &str) -> usize {
    // The pattern is matched without the `refs/heads/` that `--branches` takes off; a branch name holds no glob character.
    let own = format!("--exclude={branch}");
    let tip = format!("refs/heads/{branch}");
    git.probe(&["rev-list", "--count", &tip, "--not", &own, "--branches", "--tags", "--remotes", "--"])
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Deletes a local branch whatever it holds: the caller has said how many commits that leaves behind and been told yes. Git itself
/// refuses the branch that is checked out.
pub fn delete_branch(git: &Git, name: &str) -> Result<(), ActionError> {
    git.run(&["branch", "-D", name])?;
    Ok(())
}

pub fn delete_tag(git: &Git, name: &str) -> Result<(), ActionError> {
    git.run(&["tag", "-d", name])?;
    Ok(())
}

/// Merges `target` into the branch that is checked out.
pub fn merge(git: &Git, target: &str) -> Result<(), ActionError> {
    require_branch(git, "merging")?;
    guard_no_operation(git)?;
    guard_conflicts("Merge", || git.run_with(&["merge", "--no-edit", target, "--"], network()))?;
    Ok(())
}

/// A merge commit has two parents; the changes are taken relative to the first.
pub fn cherry_pick(git: &Git, hash: &str, is_merge: bool) -> Result<(), ActionError> {
    guard_no_operation(git)?;
    let mut args = vec!["cherry-pick"];
    if is_merge {
        args.extend(["-m", "1"]);
    }
    args.push(hash);
    guard_conflicts("Cherry-pick", || git.run_with(&args, network()))?;
    Ok(())
}

pub fn revert(git: &Git, hash: &str, is_merge: bool) -> Result<(), ActionError> {
    guard_no_operation(git)?;
    let mut args = vec!["revert", "--no-edit"];
    if is_merge {
        args.extend(["-m", "1"]);
    }
    args.push(hash);
    guard_conflicts("Revert", || git.run_with(&args, network()))?;
    Ok(())
}

/// Moves the branch that is checked out to `hash`. Hard also puts the files back and drops what is uncommitted.
pub fn reset(git: &Git, hash: &str, mode: ResetMode) -> Result<(), ActionError> {
    require_branch(git, "resetting")?;
    guard_no_operation(git)?;
    git.run(&["reset", mode.flag(), hash, "--"])?;
    Ok(())
}

/// What the menus ask the window to run, one at a time off the UI thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefAction {
    Checkout { target: String, kind: CheckoutKind },
    CreateBranch { name: String, from: String },
    CreateTag { name: String, at: String, message: Option<String> },
    DeleteBranch { name: String },
    DeleteTag { name: String },
    Merge { target: String },
    CherryPick { hash: String, is_merge: bool },
    Revert { hash: String, is_merge: bool },
    Reset { hash: String, mode: ResetMode },
}

impl RefAction {
    /// The word for the status line while it runs.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Checkout { .. } => "Checking out",
            Self::CreateBranch { .. } => "Creating the branch",
            Self::CreateTag { .. } => "Creating the tag",
            Self::DeleteBranch { .. } => "Deleting the branch",
            Self::DeleteTag { .. } => "Deleting the tag",
            Self::Merge { .. } => "Merging",
            Self::CherryPick { .. } => "Cherry-picking",
            Self::Revert { .. } => "Reverting",
            Self::Reset { .. } => "Resetting",
        }
    }

    /// The name of the action as a noun, for the heading of the dialog that says it failed.
    pub fn noun(&self) -> &'static str {
        match self {
            Self::Checkout { .. } => "Checkout",
            Self::CreateBranch { .. } => "Branch creation",
            Self::CreateTag { .. } => "Tag creation",
            Self::DeleteBranch { .. } => "Branch deletion",
            Self::DeleteTag { .. } => "Tag deletion",
            Self::Merge { .. } => "Merge",
            Self::CherryPick { .. } => "Cherry-pick",
            Self::Revert { .. } => "Revert",
            Self::Reset { .. } => "Reset",
        }
    }

    pub fn run(&self, git: &Git) -> Result<(), ActionError> {
        match self {
            Self::Checkout { target, kind } => checkout(git, target, *kind),
            Self::CreateBranch { name, from } => create_branch(git, name, from),
            Self::CreateTag { name, at, message } => create_tag(git, name, at, message.as_deref()),
            Self::DeleteBranch { name } => delete_branch(git, name),
            Self::DeleteTag { name } => delete_tag(git, name),
            Self::Merge { target } => merge(git, target),
            Self::CherryPick { hash, is_merge } => cherry_pick(git, hash, *is_merge),
            Self::Revert { hash, is_merge } => revert(git, hash, *is_merge),
            Self::Reset { hash, mode } => reset(git, hash, *mode),
        }
    }
}

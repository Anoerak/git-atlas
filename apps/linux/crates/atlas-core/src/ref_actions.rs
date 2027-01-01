//! Port of ref-actions.swift and history-actions.swift: checkout, a new branch or tag, deleting one, merge, cherry-pick, revert and
//! reset. The history actions stop at once when a merge, rebase, cherry-pick or revert is half done, and a run that stops on conflicts
//! is told as such, the operation being left for the person to continue or abort.

use crate::action_error::ActionError;
use crate::action_support::{
    CHERRY_PICK_STOPPED, MERGE_STOPPED, REBASE_STOPPED, REVERT_STOPPED, explain_local_changes, guard_conflicts,
    guard_no_operation, network, require_branch, said,
};
use crate::git::Git;
use crate::move_plan::move_branch;
use crate::pick_plan::pick_onto;
use crate::remote_actions::list_remotes;
use crate::stash_actions::{apply_stash, drop_stash, pop_stash};
use crate::text::{n_, tl};
use crate::tlf;

/// How a merge goes when the branch could simply move forward: let it, or always make a merge commit (`git merge --no-ff`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MergeMode {
    #[default]
    FastForward,
    NoFastForward,
}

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
    remotes.into_iter().find_map(|remote| {
        reference.strip_prefix(&format!("{remote}/")).map(|branch| (remote.clone(), branch.to_string()))
    })
}

pub fn checkout(git: &Git, target: &str, kind: CheckoutKind) -> Result<(), ActionError> {
    let remote_branch = match kind {
        CheckoutKind::Remote => Some(
            split_remote_ref(git, target)
                .ok_or_else(|| ActionError::refused(tlf!("{target} is not a remote branch.", target = target)))?
                .1,
        ),
        _ => None,
    };
    explain_local_changes(|| match (kind, remote_branch) {
        (CheckoutKind::Remote, Some(branch)) => {
            let exists = git.probe(&["rev-parse", "--verify", "-q", &format!("refs/heads/{branch}")]).is_some();
            // The local name is given, because `checkout --track origin/x` takes everything after the first slash as the name, which is
            // wrong for a remote called "team/origin".
            if exists {
                git.run(&["checkout", &branch, "--"])
            } else {
                git.run(&["checkout", "-b", &branch, "--track", target, "--"])
            }
            .map(drop)
        }
        (CheckoutKind::Branch, _) => git.run(&["checkout", target, "--"]).map(drop),
        _ => git.run(&["checkout", "--detach", target, "--"]).map(drop),
    })
}

/// What is wrong with a name for a new branch; None when it is fine.
pub fn branch_name_error(git: &Git, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some(tl("Enter a name."));
    }
    git.probe(&["check-ref-format", "--branch", name])
        .is_none()
        .then(|| tlf!("\"{name}\" is not a valid branch name.", name = name))
}

pub fn tag_name_error(git: &Git, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some(tl("Enter a name."));
    }
    git.probe(&["check-ref-format", &format!("refs/tags/{name}")])
        .is_none()
        .then(|| tlf!("\"{name}\" is not a valid tag name.", name = name))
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

/// The name of a remote branch without the remote's name in front, as the graph writes it.
fn branch_on(remote: &str, name: &str) -> String {
    name.strip_prefix(&format!("{remote}/")).unwrap_or(name).to_string()
}

/// Deletes a branch on its remote, for everyone. `name` may carry the remote's name in front, as the graph writes a remote branch.
pub fn delete_remote_branch(git: &Git, remote: &str, name: &str) -> Result<(), ActionError> {
    git.run_with(&["push", "--", remote, &format!(":refs/heads/{}", branch_on(remote, name))], network())?;
    Ok(())
}

/// The question before a branch is deleted on its remote: the heading and what it does.
pub fn delete_remote_question(remote: &str, name: &str) -> (String, String) {
    (
        tlf!("Delete {branch} from {remote}?", branch = branch_on(remote, name), remote = remote),
        tl("This removes the branch on the remote for everyone."),
    )
}

/// Gives a local branch another name, the one that is checked out included. Only the local name changes.
pub fn rename_branch(git: &Git, from: &str, to: &str) -> Result<(), ActionError> {
    if let Some(why) = branch_name_error(git, to) {
        return Err(ActionError::refused(why));
    }
    let to = to.trim();
    if to == from {
        return Err(ActionError::refused(tl("The branch already has that name.")));
    }
    if git.probe(&["rev-parse", "-q", "--verify", &format!("refs/heads/{to}")]).is_some() {
        return Err(ActionError::refused(tlf!("A branch named {name} exists already.", name = to)));
    }
    git.run(&["branch", "-m", from, to])?;
    Ok(())
}

/// What a person renaming `branch` should know first when it follows a remote branch, which keeps its name there; None when it follows none.
pub fn rename_note(git: &Git, branch: &str) -> Option<String> {
    let upstream = git.probe(&["rev-parse", "--abbrev-ref", &format!("{branch}@{{upstream}}")])?;
    Some(tlf!(
        "{branch} follows {upstream}. Only the local name changes: the branch keeps its name on the remote.",
        branch = branch,
        upstream = upstream.trim()
    ))
}

/// Sends one tag to a remote. A tag the remote has under another commit is refused by git, and the tag is not moved.
pub fn push_tag(git: &Git, remote: &str, name: &str) -> Result<(), ActionError> {
    if git.probe(&["rev-parse", "-q", "--verify", &format!("refs/tags/{name}")]).is_none() {
        return Err(ActionError::refused(tlf!("There is no tag named {name}.", name = name)));
    }
    git.run_with(&["push", "--", remote, &format!("refs/tags/{name}")], network())?;
    Ok(())
}

pub fn delete_tag(git: &Git, name: &str) -> Result<(), ActionError> {
    git.run(&["tag", "-d", name])?;
    Ok(())
}

/// Merges `target` into the branch that is checked out.
pub fn merge(git: &Git, target: &str, mode: MergeMode) -> Result<(), ActionError> {
    require_branch(git, n_("Check out a branch before merging."))?;
    guard_no_operation(git)?;
    let no_ff: &[&str] = if mode == MergeMode::NoFastForward { &["--no-ff"] } else { &[] };
    let args: Vec<&str> = [&["merge", "--no-edit"][..], no_ff, &[target, "--"]].concat();
    guard_conflicts(MERGE_STOPPED, || git.run_with(&args, network()))?;
    Ok(())
}

/// Replays the branch that is checked out on top of `onto`. Git refuses when files are changed, which is said in words to act on.
pub fn rebase(git: &Git, onto: &str) -> Result<(), ActionError> {
    guard_no_operation(git)?;
    require_branch(git, n_("Check out a branch before rebasing."))?;
    match guard_conflicts(REBASE_STOPPED, || git.run_with(&["rebase", onto, "--"], network())) {
        Err(ActionError::Git(error)) if said(&error, &["cannot rebase"]) => Err(ActionError::refused(tl(
            "Rebase needs a clean working tree. Commit or stash your local changes, then try again.",
        ))),
        other => other.map(|_| ()),
    }
}

/// A merge commit has two parents; the changes are taken relative to the first.
pub fn cherry_pick(git: &Git, hash: &str, is_merge: bool) -> Result<(), ActionError> {
    guard_no_operation(git)?;
    let mut args = vec!["cherry-pick"];
    if is_merge {
        args.extend(["-m", "1"]);
    }
    args.push(hash);
    guard_conflicts(CHERRY_PICK_STOPPED, || git.run_with(&args, network()))?;
    Ok(())
}

pub fn revert(git: &Git, hash: &str, is_merge: bool) -> Result<(), ActionError> {
    guard_no_operation(git)?;
    let mut args = vec!["revert", "--no-edit"];
    if is_merge {
        args.extend(["-m", "1"]);
    }
    args.push(hash);
    guard_conflicts(REVERT_STOPPED, || git.run_with(&args, network()))?;
    Ok(())
}

/// Moves the branch that is checked out to `hash`. Hard also puts the files back and drops what is uncommitted.
pub fn reset(git: &Git, hash: &str, mode: ResetMode) -> Result<(), ActionError> {
    require_branch(git, n_("Check out a branch before resetting."))?;
    guard_no_operation(git)?;
    git.run(&["reset", mode.flag(), hash, "--"])?;
    Ok(())
}

/// What the menus ask the window to run, one at a time off the UI thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefAction {
    Checkout {
        target: String,
        kind: CheckoutKind,
    },
    CreateBranch {
        name: String,
        from: String,
    },
    CreateTag {
        name: String,
        at: String,
        message: Option<String>,
    },
    DeleteBranch {
        name: String,
    },
    DeleteTag {
        name: String,
    },
    RenameBranch {
        from: String,
        to: String,
    },
    DeleteRemoteBranch {
        remote: String,
        name: String,
    },
    PushTag {
        remote: String,
        name: String,
    },
    Merge {
        target: String,
        mode: MergeMode,
    },
    Rebase {
        onto: String,
    },
    /// A local branch to a commit; what it would do was shown first.
    MoveBranch {
        branch: String,
        hash: String,
    },
    /// A commit onto another local branch, built on a copy; `record` adds the line `git cherry-pick -x` adds.
    PickOnto {
        hash: String,
        target: String,
        record: bool,
        checkout: bool,
    },
    CherryPick {
        hash: String,
        is_merge: bool,
    },
    Revert {
        hash: String,
        is_merge: bool,
    },
    Reset {
        hash: String,
        mode: ResetMode,
    },
    /// A stash is named by its commit; where it is listed is looked up when the action runs.
    ApplyStash {
        hash: String,
    },
    PopStash {
        hash: String,
    },
    DropStash {
        hash: String,
    },
}

impl RefAction {
    /// The word for the status line while it runs.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Checkout { .. } => n_("Checking out"),
            Self::CreateBranch { .. } => n_("Creating the branch"),
            Self::CreateTag { .. } => n_("Creating the tag"),
            Self::DeleteBranch { .. } => n_("Deleting the branch"),
            Self::DeleteTag { .. } => n_("Deleting the tag"),
            Self::RenameBranch { .. } => n_("Renaming the branch"),
            Self::DeleteRemoteBranch { .. } => n_("Deleting the remote branch"),
            Self::PushTag { .. } => n_("Pushing the tag"),
            Self::Merge { .. } => n_("Merging"),
            Self::Rebase { .. } => n_("Rebasing"),
            Self::MoveBranch { .. } => n_("Moving the branch"),
            Self::PickOnto { .. } => n_("Cherry-picking"),
            Self::CherryPick { .. } => n_("Cherry-picking"),
            Self::Revert { .. } => n_("Reverting"),
            Self::Reset { .. } => n_("Resetting"),
            Self::ApplyStash { .. } | Self::PopStash { .. } => n_("Applying the stash"),
            Self::DropStash { .. } => n_("Dropping the stash"),
        }
    }

    /// The name of the action as a noun, for the heading of the dialog that says it failed.
    pub fn noun(&self) -> &'static str {
        match self {
            Self::Checkout { .. } => n_("Checkout"),
            Self::CreateBranch { .. } => n_("Branch creation"),
            Self::CreateTag { .. } => n_("Tag creation"),
            Self::DeleteBranch { .. } => n_("Branch deletion"),
            Self::DeleteTag { .. } => n_("Tag deletion"),
            Self::RenameBranch { .. } => n_("Branch rename"),
            Self::DeleteRemoteBranch { .. } => n_("Remote branch deletion"),
            Self::PushTag { .. } => n_("Tag push"),
            Self::Merge { .. } => n_("Merge"),
            Self::Rebase { .. } => n_("Rebase"),
            Self::MoveBranch { .. } => n_("Branch move"),
            Self::PickOnto { .. } => n_("Cherry-pick"),
            Self::CherryPick { .. } => n_("Cherry-pick"),
            Self::Revert { .. } => n_("Revert"),
            Self::Reset { .. } => n_("Reset"),
            Self::ApplyStash { .. } => n_("Stash apply"),
            Self::PopStash { .. } => n_("Stash pop"),
            Self::DropStash { .. } => n_("Stash drop"),
        }
    }

    /// What is worth saying when it worked: the changes of a push or a deletion on a remote show nowhere in the window.
    pub fn done_note(&self) -> Option<String> {
        match self {
            Self::Rebase { .. } => {
                Some(tl("Rebased. If the branch was already pushed, publishing it needs a force push."))
            }
            Self::PushTag { remote, name } => {
                Some(tlf!("Pushed the tag {name} to {remote}.", name = name, remote = remote))
            }
            Self::DeleteRemoteBranch { remote, name } => {
                Some(tlf!("Deleted {branch} from {remote}.", branch = branch_on(remote, name), remote = remote))
            }
            _ => None,
        }
    }

    pub fn run(&self, git: &Git) -> Result<(), ActionError> {
        match self {
            Self::Checkout { target, kind } => checkout(git, target, *kind),
            Self::CreateBranch { name, from } => create_branch(git, name, from),
            Self::CreateTag { name, at, message } => create_tag(git, name, at, message.as_deref()),
            Self::DeleteBranch { name } => delete_branch(git, name),
            Self::DeleteTag { name } => delete_tag(git, name),
            Self::RenameBranch { from, to } => rename_branch(git, from, to),
            Self::DeleteRemoteBranch { remote, name } => delete_remote_branch(git, remote, name),
            Self::PushTag { remote, name } => push_tag(git, remote, name),
            Self::Merge { target, mode } => merge(git, target, *mode),
            Self::Rebase { onto } => rebase(git, onto),
            Self::MoveBranch { branch, hash } => move_branch(git, branch, hash).map(|_| ()),
            Self::PickOnto { hash, target, record, checkout } => {
                pick_onto(git, hash, target, *record, *checkout).map(|_| ())
            }
            Self::CherryPick { hash, is_merge } => cherry_pick(git, hash, *is_merge),
            Self::Revert { hash, is_merge } => revert(git, hash, *is_merge),
            Self::Reset { hash, mode } => reset(git, hash, *mode),
            Self::ApplyStash { hash } => apply_stash(git, hash),
            Self::PopStash { hash } => pop_stash(git, hash),
            Self::DropStash { hash } => drop_stash(git, hash),
        }
    }
}

//! Port of health-actions.swift: the question before branches are deleted, the checks that stop a run, and the run itself.

use crate::action_support::current_branch;
use crate::commit::short_hash;
use crate::git::Git;
use crate::health_model::DeleteItem;
use crate::health_parse::{CHECKED_OUT_ELSEWHERE, CHECKED_OUT_HERE, MAIN_BRANCH, base_name_of, protected_reason};
use crate::ref_actions::delete_remote_branch;
use crate::remote_actions::list_remotes;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

const LISTED: usize = 8;
const MAX_REPORTED: usize = 3;

fn bullets(names: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = names.iter().take(LISTED).map(|name| format!("- {name}")).collect();
    if names.len() > LISTED {
        lines.push(format!("- {}", tlf!("and {count} more", count = names.len() - LISTED)));
    }
    lines
}

/// What the window asks before deleting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteQuestion {
    pub heading: String,
    pub detail: String,
    pub verb: &'static str,
}

/// A plain question when everything is merged, a stronger one when commits would be left behind.
pub fn delete_question(items: &[DeleteItem], base: Option<&str>) -> DeleteQuestion {
    let mut remotes: Vec<&str> = Vec::new();
    for remote in items.iter().filter_map(|item| item.remote.as_deref()) {
        if !remotes.contains(&remote) {
            remotes.push(remote);
        }
    }
    let unmerged: Vec<&DeleteItem> = items.iter().filter(|item| item.unmerged).collect();
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    let mut lines = bullets(&names);
    lines.push(String::new());
    if unmerged.is_empty() {
        lines.push(match base {
            Some(base) => tlf!("Their commits are all in {base}.", base = base),
            None => tl("Their commits are all in the main branch."),
        });
    } else {
        lines.push(match base {
            Some(base) => tlnf!(
                "{count} branch has commits that {base} does not have:",
                "{count} branches have commits that {base} does not have:",
                unmerged.len(),
                base = base
            ),
            None => tlnf!(
                "{count} branch has commits that the main branch does not have:",
                "{count} branches have commits that the main branch does not have:",
                unmerged.len()
            ),
        });
        lines.extend(bullets(&unmerged.iter().map(|item| item.name.as_str()).collect::<Vec<_>>()));
        lines.push(String::new());
        lines.push(if remotes.is_empty() {
            tl("The commits stay in the reflog for a while, and `git branch <name> <hash>` brings a branch back.")
        } else {
            tl("Those commits may be lost, because nothing else points to them.")
        });
    }
    if !remotes.is_empty() {
        lines.push(String::new());
        lines.push(tl("This removes the branches on the remote for everyone."));
    }
    let heading = match remotes.as_slice() {
        [] => tlnf!("Delete {count} branch?", "Delete {count} branches?", items.len()),
        [only] => tlnf!(
            "Delete {count} branch from {remote}?",
            "Delete {count} branches from {remote}?",
            items.len(),
            remote = only
        ),
        _ => tlnf!("Delete {count} branch from the remotes?", "Delete {count} branches from the remotes?", items.len()),
    };
    DeleteQuestion {
        heading,
        detail: lines.join("\n"),
        verb: if unmerged.is_empty() { n_("Delete") } else { n_("Delete anyway") },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkDeletion {
    pub deleted: Vec<DeleteItem>,
    pub skipped: Vec<String>,
    pub message: String,
}

impl BulkDeletion {
    pub fn ok(&self) -> bool {
        self.skipped.is_empty()
    }
}

// The reason a branch is left alone, or none when it can go.
fn refusal(
    item: &DeleteItem,
    current: Option<&str>,
    base_name: Option<&str>,
    remote_names: &[String],
) -> Option<String> {
    let branch = match &item.remote {
        Some(remote) => item.name.get(remote.len() + 1..).unwrap_or(&item.name),
        None => &item.name,
    };
    if let Some(reason) = protected_reason(branch, item.remote.is_none() && Some(branch) == current, false, base_name) {
        // The row's reasons, as they read after a branch name and a colon.
        return Some(tl(match reason {
            CHECKED_OUT_HERE => n_("checked out here"),
            CHECKED_OUT_ELSEWHERE => n_("checked out in another worktree"),
            MAIN_BRANCH => n_("main branch"),
            _ => n_("release branch"),
        }));
    }
    match &item.remote {
        Some(remote) if !remote_names.is_empty() && !remote_names.contains(remote) => {
            Some(tl("that remote no longer exists"))
        }
        _ => None,
    }
}

/// Why nothing can be deleted, or none when every ticked branch may go; checked before the question is asked.
pub fn deletion_blocked(git: &Git, items: &[DeleteItem], base: Option<&str>) -> Option<String> {
    if items.is_empty() {
        return Some(tl("No branches are selected."));
    }
    let (now, names) = (current_branch(git), list_remotes(git));
    let base_name = base_name_of(base, &names);
    let blocked: Vec<String> = items
        .iter()
        .filter_map(|item| {
            refusal(item, now.as_deref(), base_name.as_deref(), &names).map(|why| format!("{}: {why}", item.name))
        })
        .collect();
    (!blocked.is_empty()).then(|| {
        let reasons = blocked.iter().take(MAX_REPORTED).cloned().collect::<Vec<_>>().join("; ");
        tlf!("Nothing was deleted. {reasons}.", reasons = reasons)
    })
}

// The branch must still be where the list saw it, so commits made since are never deleted unseen.
fn unchanged(git: &Git, item: &DeleteItem) -> Option<&'static str> {
    let name =
        if item.remote.is_some() { format!("refs/remotes/{}", item.name) } else { format!("refs/heads/{}", item.name) };
    match git
        .probe(&["rev-parse", "--verify", "-q", &name])
        .map(|text| text.trim().to_string())
        .filter(|at| !at.is_empty())
    {
        None => Some(n_("it does not exist any more")),
        Some(at) if at != item.hash => Some(n_("it has new commits since the list was read")),
        Some(_) => None,
    }
}

pub fn delete_branches(git: &Git, items: &[DeleteItem]) -> BulkDeletion {
    let mut deleted: Vec<DeleteItem> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    // Local branches are independent. A remote that fails once will fail again, so the first remote failure ends the run.
    let ordered =
        items.iter().filter(|item| item.remote.is_none()).chain(items.iter().filter(|item| item.remote.is_some()));
    for item in ordered {
        if let Some(changed) = unchanged(git, item) {
            skipped.push(format!("{}: {}", item.name, tl(changed)));
            continue;
        }
        let result = match &item.remote {
            Some(remote) => delete_remote_branch(git, remote, &item.name).map_err(|error| error.message()),
            None => git.run(&["branch", "-D", "--", &item.name]).map(drop).map_err(|error| error.message()),
        };
        match result {
            Ok(()) => deleted.push(item.clone()),
            Err(message) => {
                skipped.push(format!("{}: {message}", item.name));
                if item.remote.is_some() {
                    break;
                }
            }
        }
    }
    let lost: Vec<String> = deleted
        .iter()
        .filter(|item| item.unmerged && item.remote.is_none())
        .take(MAX_REPORTED)
        .map(|item| tlf!("{branch} was at {commit}", branch = item.name, commit = short_hash(&item.hash)))
        .collect();
    let recover = if lost.is_empty() {
        String::new()
    } else {
        format!(" {}", tlf!("To bring one back: {branches}.", branches = lost.join(", ")))
    };
    let message = if skipped.is_empty() {
        format!("{}{recover}", tlnf!("Deleted {count} branch.", "Deleted {count} branches.", deleted.len()))
    } else {
        let mut reasons = skipped.iter().take(MAX_REPORTED).cloned().collect::<Vec<_>>().join("; ");
        if skipped.len() > MAX_REPORTED {
            reasons = tlnf!(
                "{reasons} and {count} more",
                "{reasons} and {count} more",
                skipped.len() - MAX_REPORTED,
                reasons = reasons
            );
        }
        let done = tlf!(
            "Deleted {deleted} of {total}. {reasons}.",
            deleted = deleted.len(),
            total = items.len(),
            reasons = reasons
        );
        format!("{done}{recover}")
    };
    BulkDeletion { deleted, skipped, message }
}

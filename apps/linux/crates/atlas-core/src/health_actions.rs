//! Port of health-actions.swift: the question before branches are deleted, the checks that stop a run, and the run itself.

use crate::action_support::current_branch;
use crate::commit::short_hash;
use crate::git::Git;
use crate::health_model::DeleteItem;
use crate::health_parse::{base_name_of, protected_reason};
use crate::ref_actions::delete_remote_branch;
use crate::remote_actions::list_remotes;

const LISTED: usize = 8;
const MAX_REPORTED: usize = 3;

fn branches_text(count: usize) -> String {
    format!("{count} {}", if count == 1 { "branch" } else { "branches" })
}

fn bullets(names: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = names.iter().take(LISTED).map(|name| format!("- {name}")).collect();
    if names.len() > LISTED {
        lines.push(format!("- and {} more", names.len() - LISTED));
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
    let from = match remotes.as_slice() {
        [] => String::new(),
        [only] => format!(" from {only}"),
        _ => " from the remotes".to_string(),
    };
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    let mut lines = bullets(&names);
    lines.push(String::new());
    if unmerged.is_empty() {
        lines.push(match base {
            Some(base) => format!("Their commits are all in {base}."),
            None => "Their commits are all in the main branch.".into(),
        });
    } else {
        let (verb, base) = (if unmerged.len() == 1 { "has" } else { "have" }, base.unwrap_or("the main branch"));
        lines.push(format!("{} {verb} commits that {base} does not have:", branches_text(unmerged.len())));
        lines.extend(bullets(&unmerged.iter().map(|item| item.name.as_str()).collect::<Vec<_>>()));
        lines.push(String::new());
        lines.push(if remotes.is_empty() {
            "The commits stay in the reflog for a while, and `git branch <name> <hash>` brings a branch back.".into()
        } else {
            "Those commits may be lost, because nothing else points to them.".into()
        });
    }
    if !remotes.is_empty() {
        lines.push(String::new());
        lines.push("This removes the branches on the remote for everyone.".into());
    }
    DeleteQuestion {
        heading: format!("Delete {}{from}?", branches_text(items.len())),
        detail: lines.join("\n"),
        verb: if unmerged.is_empty() { "Delete" } else { "Delete anyway" },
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
        return Some(reason.to_lowercase());
    }
    match &item.remote {
        Some(remote) if !remote_names.is_empty() && !remote_names.contains(remote) => {
            Some("that remote no longer exists".into())
        }
        _ => None,
    }
}

/// Why nothing can be deleted, or none when every ticked branch may go; checked before the question is asked.
pub fn deletion_blocked(git: &Git, items: &[DeleteItem], base: Option<&str>) -> Option<String> {
    if items.is_empty() {
        return Some("No branches are selected.".into());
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
        format!("Nothing was deleted. {}.", blocked.iter().take(MAX_REPORTED).cloned().collect::<Vec<_>>().join("; "))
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
        None => Some("it does not exist any more"),
        Some(at) if at != item.hash => Some("it has new commits since the list was read"),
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
            skipped.push(format!("{}: {changed}", item.name));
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
        .map(|item| format!("{} was at {}", item.name, short_hash(&item.hash)))
        .collect();
    let recover = if lost.is_empty() { String::new() } else { format!(" To bring one back: {}.", lost.join(", ")) };
    let message = if skipped.is_empty() {
        format!("Deleted {}.{recover}", branches_text(deleted.len()))
    } else {
        let more = if skipped.len() > MAX_REPORTED {
            format!(" and {} more", skipped.len() - MAX_REPORTED)
        } else {
            String::new()
        };
        format!(
            "Deleted {} of {}. {}{more}.{recover}",
            deleted.len(),
            items.len(),
            skipped.iter().take(MAX_REPORTED).cloned().collect::<Vec<_>>().join("; ")
        )
    };
    BulkDeletion { deleted, skipped, message }
}

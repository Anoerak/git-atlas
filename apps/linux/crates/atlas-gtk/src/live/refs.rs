//! The menus of commits and refs: what each choice asks the user first, and the run it ends in. A question that cannot be taken back
//! says what is lost, and a name is checked by git before it is used.

use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::ref_actions::{RefAction, ResetMode, branch_name_error, delete_remote_question, rename_note, tag_name_error, unmerged_commits};
use atlas_core::remote_actions::list_remotes;
use atlas_core::remote_url::remote_commit_page;
use atlas_core::worktree_actions::{DiscardTarget, discard_question};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use crate::pick::Pick;
use crate::prompts;
use crate::ref_prompts::{confirm, form};

pub(super) fn pick(live: &Rc<Live>, pick: Pick) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        if let Some(action) = ask(&live, pick).await
            && !live.cancel.is_cancelled()
        {
            enqueue(&live, Job::Ref(action));
        }
    });
}

/// Files the person asked to throw away: what is lost is said first, and nothing runs until they say yes.
pub(super) fn discard(live: &Rc<Live>, targets: Vec<DiscardTarget>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (heading, body) = discard_question(&targets);
        if confirm(&live.ui, &heading, &body, "Discard", true).await && !live.cancel.is_cancelled() {
            enqueue(&live, Job::Discard(targets));
        }
    });
}

// The Compare page with the two refs filled in, keeping the way the files are listed.
fn compare_refs(live: &Rc<Live>, base: String, target: String) {
    // A commit is shown by its first characters, as everywhere else; git reads them the same.
    let shown = |name: String| if name.len() >= 40 && name.bytes().all(|byte| byte.is_ascii_hexdigit()) { name[..10].to_string() } else { name };
    let (base, target) = (shown(base), shown(target));
    let view = live.view.clone();
    let mode = view.compare.choice().mode;
    live.ui.go(crate::sidebar::Place::Compare);
    view.compare.set_choice(&crate::compare::Choice { base: Some(base), target: Some(target), mode });
    crate::panels::focus_soon(Rc::new(move || view.compare.focus_list()));
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

// A name for a branch or a tag, asked again with git's own verdict until it is one or the user gives up.
async fn named(live: &Rc<Live>, heading: &str, body: &str, verb: &str, fields: &[&str], initial: &[&str], check: fn(&Git, &str) -> Option<String>) -> Option<Vec<String>> {
    let mut error: Option<String> = None;
    let mut initial: Vec<String> = initial.iter().map(|text| text.to_string()).collect();
    loop {
        let start: Vec<&str> = initial.iter().map(String::as_str).collect();
        let values = form(&live.ui, heading, body, verb, fields, &start, error.as_deref()).await?;
        // What was typed is what comes back when the name has to be asked again.
        initial = values.clone();
        let (root, cancel, name) = (live.root.clone(), live.cancel.clone(), values[0].clone());
        let problem = gio::spawn_blocking(move || check(&Git::new(root).with_cancel(cancel), &name)).await.ok()?;
        if live.cancel.is_cancelled() {
            return None;
        }
        match problem {
            None => return Some(values),
            Some(text) => error = Some(text),
        }
    }
}

async fn ask(live: &Rc<Live>, pick: Pick) -> Option<RefAction> {
    let into = live.shown.borrow().0.graph.head_name.clone().unwrap_or_else(|| "the branch that is checked out".to_string());
    match pick {
        Pick::Checkout { target, kind } => Some(RefAction::Checkout { target, kind }),
        Pick::CreateBranch { at } => {
            let body = format!("It starts at {} and is checked out.", short_hash(&at));
            let values = named(live, "Create a branch", &body, "Create", &["Branch name"], &[], branch_name_error).await?;
            Some(RefAction::CreateBranch { name: values[0].trim().to_string(), from: at })
        }
        Pick::CreateTag { at } => {
            let body = format!("It points at {}. A message makes it an annotated tag.", short_hash(&at));
            let values = named(live, "Create a tag", &body, "Create", &["Tag name", "Message (optional)"], &[], tag_name_error).await?;
            Some(RefAction::CreateTag { name: values[0].trim().to_string(), at, message: Some(values[1].clone()) })
        }
        Pick::Merge { target, name } => {
            let body = "Git adds a merge commit, or just moves the branch forward when it can. If both sides changed the same lines the merge stops, and you resolve it in the Changes page.";
            confirm(&live.ui, &format!("Merge {name} into {into}?"), body, "Merge", false).await.then_some(RefAction::Merge { target })
        }
        Pick::CherryPick { hash, subject, is_merge } => {
            let mut body = format!("\"{subject}\" is copied onto {into} as a new commit.");
            if is_merge {
                body.push_str("\n\nIt is a merge commit: its changes are taken against its first parent.");
            }
            let heading = format!("Cherry-pick {}?", short_hash(&hash));
            confirm(&live.ui, &heading, &body, "Cherry-pick", false).await.then_some(RefAction::CherryPick { hash, is_merge })
        }
        Pick::Revert { hash, subject, is_merge } => {
            let mut body = format!("A new commit on {into} undoes \"{subject}\". Nothing is rewritten.");
            if is_merge {
                body.push_str("\n\nIt is a merge commit: its changes are taken against its first parent.");
            }
            let heading = format!("Revert {}?", short_hash(&hash));
            confirm(&live.ui, &heading, &body, "Revert", false).await.then_some(RefAction::Revert { hash, is_merge })
        }
        Pick::Reset { hash, subject, mode } => {
            let (verb, body, destructive) = match mode {
                ResetMode::Soft => ("Soft reset", format!("{into} moves to \"{subject}\". The changes of the commits after it stay staged."), false),
                ResetMode::Mixed => ("Mixed reset", format!("{into} moves to \"{subject}\". The changes of the commits after it stay in your files, unstaged."), false),
                ResetMode::Hard => (
                    "Hard reset",
                    format!("{into} moves to \"{subject}\". The commits after it are dropped from the branch, and every uncommitted change in your files is lost for good."),
                    true,
                ),
            };
            let heading = format!("Reset {into} to {}?", short_hash(&hash));
            confirm(&live.ui, &heading, &body, verb, destructive).await.then_some(RefAction::Reset { hash, mode })
        }
        Pick::DeleteBranch { name } => {
            let (root, cancel, branch) = (live.root.clone(), live.cancel.clone(), name.clone());
            let held = gio::spawn_blocking(move || unmerged_commits(&Git::new(root).with_cancel(cancel), &branch)).await.unwrap_or(0);
            let body = if held == 0 {
                "Every commit on it is also on another branch, a tag or a remote branch. Only the name goes.".to_string()
            } else {
                let (verb, them) = if held == 1 { ("is", "it is") } else { ("are", "they are") };
                format!("{} on it {verb} on no other branch, tag or remote branch. Once the branch is gone {them} left in the reflog only, and git drops {} in time.", plural(held, "commit", "commits"), if held == 1 { "it" } else { "them" })
            };
            confirm(&live.ui, &format!("Delete {name}?"), &body, "Delete branch", true).await.then_some(RefAction::DeleteBranch { name })
        }
        Pick::RenameBranch { name } => {
            let (root, cancel, branch) = (live.root.clone(), live.cancel.clone(), name.clone());
            let note = gio::spawn_blocking(move || rename_note(&Git::new(root).with_cancel(cancel), &branch)).await.ok().flatten();
            let body = note.unwrap_or_else(|| format!("Choose a new name for {name}."));
            let values = named(live, &format!("Rename {name}"), &body, "Rename", &["New name"], &[&name], branch_name_error).await?;
            let to = values[0].trim().to_string();
            // The name it had is no change: nothing runs.
            (to != name).then_some(RefAction::RenameBranch { from: name, to })
        }
        Pick::DeleteRemoteBranch { remote, name } => {
            let (heading, body) = delete_remote_question(&remote, &name);
            confirm(&live.ui, &heading, &body, "Delete", true).await.then_some(RefAction::DeleteRemoteBranch { remote, name })
        }
        Pick::PushTag { name } => {
            let (root, cancel) = (live.root.clone(), live.cancel.clone());
            let remotes = gio::spawn_blocking(move || list_remotes(&Git::new(root).with_cancel(cancel))).await.ok()?;
            let remote = match remotes.as_slice() {
                [] => {
                    live.ui.toast("This repository has no remote.");
                    return None;
                }
                [only] => only.clone(),
                _ => prompts::choose_remote(&live.ui, &format!("Push the tag {name}?"), "Which remote should get it?", "Push", &remotes).await?,
            };
            Some(RefAction::PushTag { remote, name })
        }
        Pick::DeleteTag { name } => {
            let body = "Only the tag goes; the commit stays. A copy of the tag on a remote is not touched.";
            confirm(&live.ui, &format!("Delete the tag {name}?"), body, "Delete tag", true).await.then_some(RefAction::DeleteTag { name })
        }
        Pick::ApplyStash { hash } => Some(RefAction::ApplyStash { hash }),
        Pick::PopStash { hash } => Some(RefAction::PopStash { hash }),
        Pick::DropStash { hash, reference } => {
            confirm(&live.ui, &format!("Drop {reference}?"), "The stashed changes are deleted.", "Drop", true).await.then_some(RefAction::DropStash { hash })
        }
        Pick::CompareRefs { base, target } => {
            compare_refs(live, base, target);
            None
        }
        Pick::SelectForCompare { hash } => {
            live.view.table.set_compare_selected(Some(hash.clone()));
            live.ui.toast(&format!("{} is selected. Open the menu of another commit and choose Compare with it.", short_hash(&hash)));
            None
        }
        Pick::CompareWithSelected { selected, hash } => {
            live.view.table.set_compare_selected(None);
            compare_refs(live, selected, hash);
            None
        }
        Pick::PinCommit { hash, subject } => {
            super::pins::pin(live, hash, subject);
            None
        }
        Pick::UnpinCommit { hash } => {
            super::pins::unpin(live, &hash);
            None
        }
        Pick::EditPinNote { hash } => {
            super::pins::edit_note(live, hash);
            None
        }
        Pick::OpenPullRequest { name } => {
            super::open_pull::start(live, Some(name));
            None
        }
        Pick::ToggleBranch { name } => {
            super::pins::toggle_branch(live, &name);
            None
        }
        Pick::Rebase { onto, name } => {
            let body = format!("{into} is replayed on top of {name}: its commits are copied and the old ones leave the branch. If both sides changed the same lines it stops, and you resolve it in the Changes page. Commits that were already pushed need a force push afterwards.");
            confirm(&live.ui, &format!("Rebase {into} onto {name}?"), &body, "Rebase", false).await.then_some(RefAction::Rebase { onto })
        }
        Pick::MoveBranchHere { branch, hash } => {
            super::move_dialog::start(live, branch, hash);
            None
        }
        Pick::PickOnto { hash, target } => {
            super::pick_dialog::start(live, hash, target);
            None
        }
        Pick::WhereWent { hash } => {
            super::where_dialog::start(live, hash);
            None
        }
        Pick::ReleaseNotes { from } => {
            super::notes_dialog::start(live, from);
            None
        }
        Pick::OpenOnRemote { hash } => {
            let (root, cancel) = (live.root.clone(), live.cancel.clone());
            let page = gio::spawn_blocking(move || remote_commit_page(&Git::new(root).with_cancel(cancel), &hash)).await;
            match page.unwrap_or_else(|_| Err(ActionError::refused("The action stopped unexpectedly."))) {
                Ok(url) => crate::github::open_uri(&url),
                Err(error) if error.is_cancelled() => {}
                Err(error) => crate::prompts::failed(&live.ui, "Could not open the commit", &error.message(), None),
            }
            None
        }
    }
}

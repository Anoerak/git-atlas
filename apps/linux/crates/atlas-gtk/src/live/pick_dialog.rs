//! Putting a commit on another branch: the dialog shows what would come of it, built on a copy, before the branch moves.

use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::pick_plan::{
    NO_MERGE_TREE_NOTE, PICK_CURRENT_NOTE, PICK_SAFE_NOTE, PickPlan, advance_text, checkout_hint, conflict_explain,
    conflict_heading, pick_title, read_pick_plan, stay_hint,
};
use atlas_core::ref_actions::RefAction;
use atlas_core::{ActionError, Git};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::plan_view::{headline, list, note};
use crate::conversation::form::Form;
use crate::i18n::{n_, tr, tr_f};

/// How many files the dialog lists before saying how many more there are.
const FILES_SHOWN: usize = 8;

pub(super) fn start(live: &Rc<Live>, hash: String, target: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read =
            gio::spawn_blocking(move || read_pick_plan(&Git::new(root).with_cancel(cancel), &hash, &target)).await;
        if live.cancel.is_cancelled() {
            return;
        }
        match read.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(plan) => show(&live, plan),
            Err(error) if error.is_cancelled() => {}
            Err(error) => crate::prompts::failed(
                &live.ui,
                &tr("Could not plan the cherry-pick"),
                &error.message(),
                error.output().as_deref(),
            ),
        }
    });
}

fn problem(plan: &PickPlan) -> Option<String> {
    if plan.already_has {
        return Some(tr_f!("{target} already has this commit.", target = plan.target));
    }
    if plan.empty && !plan.current {
        return Some(tr_f!("{target} already has this change, so there is nothing to add.", target = plan.target));
    }
    if plan.current {
        return None;
    }
    if !plan.supported {
        return Some(tr(NO_MERGE_TREE_NOTE));
    }
    plan.error.clone()
}

fn show(live: &Rc<Live>, plan: PickPlan) {
    let form = Form::new(&pick_title(&plan), n_("Cherry-pick"), false, 500);
    form.add(&note(&format!("{} {}", short_hash(&plan.hash), plan.subject)));
    if let Some(text) = problem(&plan) {
        form.add(&headline(false, &text, ""));
    } else if !plan.conflicts.is_empty() {
        form.add(&headline(false, &conflict_heading(plan.conflicts.len()), ""));
    } else if !plan.current {
        form.add(&headline(
            true,
            &tr("No conflicts"),
            &tr_f!(
                "{target} moves from {tip} to a new commit.",
                target = plan.target,
                tip = short_hash(&plan.target_tip)
            ),
        ));
    }
    if plan.merge {
        form.add(&note(&tr("It is a merge commit: its changes are taken against its first parent.")));
    }
    let rows: Vec<String> = plan
        .files
        .iter()
        .take(FILES_SHOWN)
        .map(|file| match (&file.conflict, file.additions, file.deletions) {
            (Some(reason), _, _) => format!("{}  ({reason})", file.path),
            (None, Some(added), Some(removed)) => format!("{}  +{added} -{removed}", file.path),
            (None, _, _) => file.path.clone(),
        })
        .collect();
    if !rows.is_empty() {
        form.add(&list(
            &if plan.conflicts.is_empty() { tr("Files") } else { tr("Files, conflicts first") },
            &rows,
            plan.files.len().saturating_sub(FILES_SHOWN),
        ));
    }
    if let Some(text) = &plan.note {
        form.add(&note(text));
    }
    if !plan.conflicts.is_empty() {
        form.add(&note(&conflict_explain(&plan.target)));
    }
    let usable = plan.usable();
    let record = gtk::CheckButton::builder().label(tr("Record where it came from in the message")).active(true).build();
    let checkout =
        gtk::CheckButton::builder().label(tr_f!("Check out {target} afterwards", target = plan.target)).build();
    let hint = note("");
    if usable {
        form.add(&record);
        if plan.current {
            form.add(&note(&tr(PICK_CURRENT_NOTE)));
        } else {
            form.add(&checkout);
            form.add(&hint);
            let stays = format!("{} {}", advance_text(&plan, None), stay_hint(plan.uncommitted));
            let goes = checkout_hint(plan.uncommitted);
            hint.set_label(&stays);
            let hint = hint.clone();
            checkout.connect_toggled(move |button| hint.set_label(if button.is_active() { &goes } else { &stays }));
            form.add(&note(&tr(PICK_SAFE_NOTE)));
        }
    }
    form.allow(usable);
    let queue = live.clone();
    form.on_accept(move |form| {
        form.finish(Ok(()));
        let action = RefAction::PickOnto {
            hash: plan.hash.clone(),
            target: plan.target.clone(),
            record: record.is_active(),
            checkout: checkout.is_active(),
        };
        enqueue(&queue, Job::Ref(action));
    });
    form.present(&live.ui.window);
}

//! Undo and reflog: where HEAD has been, and what the three choices of the dialog ask first before they run.

use std::rc::Rc;

use atlas_core::reflog::{UndoPlan, read_reflog};
use atlas_core::reflog_actions::{plan_restore, undo_question};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::reflog_dialog::{self, Choice};
use crate::i18n::tr;
use crate::pick::Pick;
use crate::ref_prompts::confirm;

pub(super) fn open(live: &Rc<Live>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let Ok(data) = gio::spawn_blocking(move || read_reflog(&Git::new(root).with_cancel(cancel))).await else {
            return;
        };
        if live.cancel.is_cancelled() {
            return;
        }
        let chosen = live.clone();
        reflog_dialog::show(&live.ui, &data, Rc::new(move |choice| chose(&chosen, choice)));
    });
}

fn chose(live: &Rc<Live>, choice: Choice) {
    match choice {
        Choice::Undo => undo(live),
        Choice::Restore(hash) => restore(live, hash),
        // The same question and the same run as "Create Branch Here" in the menu of a commit.
        Choice::Branch(hash) => super::refs::pick(live, Pick::CreateBranch { at: hash }),
    }
}

// The newest move of HEAD is read again now: what the dialog showed may be a minute old.
fn undo(live: &Rc<Live>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let planned = gio::spawn_blocking(move || {
            let data = read_reflog(&Git::new(root).with_cancel(cancel));
            data.undo.ok_or_else(|| data.undo_reason.unwrap_or_else(|| tr("There is nothing to undo.").to_string()))
        })
        .await;
        let plan: UndoPlan = match planned {
            Ok(Ok(plan)) => plan,
            Ok(Err(reason)) => return live.ui.toast(&reason),
            Err(_) => return live.ui.toast(&tr("The action stopped unexpectedly.")),
        };
        let (heading, body) = undo_question(&plan);
        if confirm(&live.ui, &heading, &body, &tr("Undo"), false).await && !live.cancel.is_cancelled() {
            enqueue(&live, Job::Undo(plan));
        }
    });
}

fn restore(live: &Rc<Live>, hash: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel, wanted) = (live.root.clone(), live.cancel.clone(), hash.clone());
        let planned = gio::spawn_blocking(move || plan_restore(&Git::new(root).with_cancel(cancel), &wanted)).await;
        let plan = match planned.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(plan) => plan,
            Err(error) if error.is_cancelled() => return,
            Err(error) => return live.ui.toast(&error.message()),
        };
        if confirm(&live.ui, &plan.question(), &plan.detail(), &tr("Restore"), false).await
            && !live.cancel.is_cancelled()
        {
            enqueue(&live, Job::Restore(hash));
        }
    });
}

//! Moving a local branch to a commit: the dialog says what the move does, and what is left behind, before anything moves.

use std::rc::Rc;

use atlas_core::move_plan::{
    MoveKind, MovePlan, PLAN_LIST, is_blocked, move_checkout_row, move_confirm_label, move_headline, move_list_heading,
    move_old_position_note, move_title, move_upstream_row, read_move_plan,
};
use atlas_core::ref_actions::RefAction;
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::plan_view::{commit_rows, headline, list, note};
use crate::conversation::form::Form;
use crate::i18n::tr;

pub(super) fn start(live: &Rc<Live>, branch: String, hash: String) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read =
            gio::spawn_blocking(move || read_move_plan(&Git::new(root).with_cancel(cancel), &branch, &hash)).await;
        if live.cancel.is_cancelled() {
            return;
        }
        match read.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
            Ok(plan) => show(&live, plan),
            Err(error) if error.is_cancelled() => {}
            Err(error) => crate::prompts::failed(
                &live.ui,
                &tr("Could not plan the move"),
                &error.message(),
                error.output().as_deref(),
            ),
        }
    });
}

fn show(live: &Rc<Live>, plan: MovePlan) {
    let forward = plan.kind == MoveKind::Forward;
    let form = Form::new(&move_title(&plan), move_confirm_label(&plan), !forward, 480);
    let (ok, strong, detail) = move_headline(&plan);
    form.add(&headline(ok, &strong, &detail));
    form.add(&note(&move_checkout_row(&plan)));
    if let Some(row) = move_upstream_row(&plan) {
        form.add(&note(&row));
    }
    let (commits, total) = if forward { (&plan.adds, plan.add_count) } else { (&plan.leaves, plan.leave_count) };
    if total > 0 {
        form.add(&list(
            &move_list_heading(&plan),
            &commit_rows(commits),
            total.saturating_sub(PLAN_LIST.min(commits.len())),
        ));
    }
    if plan.kind != MoveKind::Same {
        form.add(&note(&move_old_position_note(&plan)));
    }
    form.allow(!is_blocked(&plan));
    let queue = live.clone();
    form.on_accept(move |form| {
        form.finish(Ok(()));
        enqueue(&queue, Job::Ref(RefAction::MoveBranch { branch: plan.branch.clone(), hash: plan.to.clone() }));
    });
    form.present(&live.ui.window);
}

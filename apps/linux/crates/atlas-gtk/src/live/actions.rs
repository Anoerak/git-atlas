//! The write actions of a window: stage, unstage and commit run one after another off the UI thread, then the repository is read
//! again. A second press while one runs waits its turn, because two runs of git on one index would fail on its lock.

use std::rc::Rc;

use atlas_core::health_actions::delete_branches;
use atlas_core::health_model::DeleteItem;
use atlas_core::operation::OperationKind;
use atlas_core::operation_actions::{abort_operation, continue_operation};
use atlas_core::rebase_run::{RebaseRun, run_rebase};
use atlas_core::ref_actions::RefAction;
use atlas_core::reflog::UndoPlan;
use atlas_core::reflog_actions::{apply_undo, restore};
use atlas_core::worktree_actions::{DiscardTarget, commit, commit_message, discard, stage, unstage};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::{Live, reload};
use crate::changes::Request;
use crate::i18n::{n_, tr, tr_f};

pub(super) enum Job {
    Stage(Request),
    /// Files the person was asked about and said yes to.
    Discard(Vec<DiscardTarget>),
    Commit {
        message: String,
        amend: bool,
    },
    Continue(OperationKind),
    Abort(OperationKind),
    /// What a menu of a commit or of a ref asked for.
    Ref(RefAction),
    /// The plan of the interactive rebase editor, once Start was pressed.
    Rebase(RebaseRun),
    /// From the Undo and reflog dialog, after the question was answered.
    Undo(UndoPlan),
    Restore(String),
    /// From the Branch health dialog.
    DeleteBranches(Vec<DeleteItem>),
}

impl Job {
    fn label(&self) -> &'static str {
        match self {
            Job::Stage(request) if request.stage => n_("Staging"),
            Job::Stage(_) => n_("Unstaging"),
            Job::Discard(_) => n_("Discarding"),
            Job::Commit { amend: true, .. } => n_("Amending"),
            Job::Commit { .. } => n_("Committing"),
            Job::Continue(_) => n_("Continuing"),
            Job::Abort(_) => n_("Aborting"),
            Job::Ref(action) => action.label(),
            Job::Rebase(_) => n_("Rebasing"),
            Job::Undo(_) => n_("Undoing"),
            Job::Restore(_) => n_("Restoring"),
            Job::DeleteBranches(_) => n_("Deleting branches"),
        }
    }

    /// What is left to say when it worked: a note, or none.
    fn run(&self, git: &Git) -> Result<Option<String>, ActionError> {
        match self {
            Job::Stage(request) if request.stage => stage(git, &request.paths).map(|()| None).map_err(Into::into),
            Job::Stage(request) => unstage(git, &request.paths).map(|()| None).map_err(Into::into),
            Job::Discard(targets) => discard(git, targets).map(|()| None),
            Job::Commit { message, amend } => commit(git, message, *amend).map(|()| None),
            Job::Continue(kind) => continue_operation(git, *kind).map(|()| None),
            Job::Abort(kind) => abort_operation(git, *kind).map(|()| None),
            Job::Ref(action) => action.run(git).map(|()| action.done_note()),
            Job::Rebase(run) => run_rebase(git, run).map(|outcome| Some(outcome.message)),
            Job::Undo(plan) => apply_undo(git, plan),
            Job::Restore(hash) => restore(git, hash).map(|()| None),
            Job::DeleteBranches(items) => Ok(Some(delete_branches(git, items).message)),
        }
    }
}

pub(super) fn enqueue(live: &Rc<Live>, job: Job) {
    live.jobs.borrow_mut().push_back(job);
    pump(live);
}

/// Gives up a stopped operation once the user has said yes to the question.
pub(super) fn abort(live: &Rc<Live>, kind: OperationKind) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        if crate::prompts::abort(&live.ui, kind).await && !live.cancel.is_cancelled() {
            enqueue(&live, Job::Abort(kind));
        }
    });
}

pub(super) fn pump(live: &Rc<Live>) {
    if live.working.get() || live.cancel.is_cancelled() {
        return;
    }
    let Some(job) = live.jobs.borrow_mut().pop_front() else { return };
    live.working.set(true);
    let commit_box = live.view.changes.commit_box().clone();
    commit_box.set_running(Some(job.label()));
    commit_box.set_failure(None);
    if live.failure.replace(None).is_some() {
        crate::feed::poke();
    }
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let committing = match &job {
            Job::Commit { message, .. } => Some(message.clone()),
            Job::Stage(_)
            | Job::Discard(_)
            | Job::Continue(_)
            | Job::Abort(_)
            | Job::Ref(_)
            | Job::Rebase(_)
            | Job::Undo(_)
            | Job::Restore(_)
            | Job::DeleteBranches(_) => None,
        };
        // A menu of the graph or the sidebar runs while the Changes page, where the note is, is not shown: its failure is also said in a dialog.
        let noun = match &job {
            Job::Ref(action) => Some(action.noun()),
            Job::Rebase(_) => Some(n_("Rebase")),
            _ => None,
        };
        let done = gio::spawn_blocking(move || job.run(&Git::new(root).with_cancel(cancel))).await;
        live.working.set(false);
        let result = done.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly."))));
        match result {
            Ok(note) => {
                if let Some(text) = committing {
                    commit_box.committed(&text);
                }
                if let Some(note) = note {
                    live.ui.toast(&note);
                }
            }
            // The window was closed.
            Err(error) if error.is_cancelled() => return,
            Err(error) => {
                live.failure.replace(Some(super::remote::short_failure(&error.message())));
                crate::feed::poke();
                commit_box.set_failure(Some((&error.message(), error.output().as_deref())));
                if let Some(noun) = noun {
                    crate::prompts::failed(
                        &live.ui,
                        &tr_f!("{noun} did not finish", noun = tr(noun)),
                        &error.message(),
                        error.output().as_deref(),
                    );
                }
            }
        }
        if live.jobs.borrow().is_empty() {
            commit_box.set_running(None);
        }
        // The Branch health list, when it is open, reads the branches again.
        let refresh = live.health.borrow().clone();
        if let Some(refresh) = refresh {
            refresh();
        }
        reload(&live);
        pump(&live);
    });
}

/// Ticking Amend with an empty field shows the message that stays, so that an empty field does not look like "no message".
pub(super) fn amend_toggled(live: &Rc<Live>, on: bool) {
    let asked = live.amend_asked.get() + 1;
    live.amend_asked.set(asked);
    let commit_box = live.view.changes.commit_box().clone();
    if !on || !commit_box.message().trim().is_empty() {
        return;
    }
    let Some(head) = live.shown.borrow().0.status.head_hash.clone() else { return };
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || commit_message(&Git::new(root).with_cancel(cancel), &head)).await;
        // Only the last tick counts, and only while the field is still empty.
        if live.amend_asked.get() != asked
            || live.cancel.is_cancelled()
            || !commit_box.amending()
            || !commit_box.message().trim().is_empty()
        {
            return;
        }
        if let Ok(Some(text)) = read {
            commit_box.set_message(&text);
        }
    });
}

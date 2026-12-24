//! The write actions of a window: stage, unstage and commit run one after another off the UI thread, then the repository is read
//! again. A second press while one runs waits its turn, because two runs of git on one index would fail on its lock.

use std::rc::Rc;

use atlas_core::operation::OperationKind;
use atlas_core::operation_actions::{abort_operation, continue_operation};
use atlas_core::ref_actions::RefAction;
use atlas_core::worktree_actions::{commit, commit_message, stage, unstage};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::{Live, reload};
use crate::changes::Request;

pub(super) enum Job {
    Stage(Request),
    Commit { message: String, amend: bool },
    Continue(OperationKind),
    Abort(OperationKind),
    /// What a menu of a commit or of a ref asked for.
    Ref(RefAction),
}

impl Job {
    fn label(&self) -> &'static str {
        match self {
            Job::Stage(request) if request.stage => "Staging",
            Job::Stage(_) => "Unstaging",
            Job::Commit { amend: true, .. } => "Amending",
            Job::Commit { .. } => "Committing",
            Job::Continue(_) => "Continuing",
            Job::Abort(_) => "Aborting",
            Job::Ref(action) => action.label(),
        }
    }

    fn run(&self, git: &Git) -> Result<(), ActionError> {
        match self {
            Job::Stage(request) if request.stage => Ok(stage(git, &request.paths)?),
            Job::Stage(request) => Ok(unstage(git, &request.paths)?),
            Job::Commit { message, amend } => commit(git, message, *amend),
            Job::Continue(kind) => continue_operation(git, *kind),
            Job::Abort(kind) => abort_operation(git, *kind),
            Job::Ref(action) => action.run(git),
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
            Job::Stage(_) | Job::Continue(_) | Job::Abort(_) | Job::Ref(_) => None,
        };
        // A menu of the graph or the sidebar runs while the Changes page, where the note is, is not shown: its failure is also said in a dialog.
        let noun = match &job {
            Job::Ref(action) => Some(action.noun()),
            _ => None,
        };
        let done = gio::spawn_blocking(move || job.run(&Git::new(root).with_cancel(cancel))).await;
        live.working.set(false);
        let result = done.unwrap_or_else(|_| Err(ActionError::refused("The action stopped unexpectedly.")));
        match result {
            Ok(()) => {
                if let Some(text) = committing {
                    commit_box.committed(&text);
                }
            }
            // The window was closed.
            Err(error) if error.is_cancelled() => return,
            Err(error) => {
                live.failure.replace(Some(super::remote::short_failure(&error.message())));
                crate::feed::poke();
                commit_box.set_failure(Some((&error.message(), error.output().as_deref())));
                if let Some(noun) = noun {
                    crate::prompts::failed(&live.ui, &format!("{noun} did not finish"), &error.message(), error.output().as_deref());
                }
            }
        }
        if live.jobs.borrow().is_empty() {
            commit_box.set_running(None);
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
        if live.amend_asked.get() != asked || live.cancel.is_cancelled() || !commit_box.amending() || !commit_box.message().trim().is_empty() {
            return;
        }
        if let Ok(Some(text)) = read {
            commit_box.set_message(&text);
        }
    });
}

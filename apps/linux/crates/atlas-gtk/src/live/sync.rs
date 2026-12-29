//! Fetch, Pull and Push of a repository. Git runs off the UI thread; the questions between its steps (how to combine, which remote,
//! whether to force) are asked on it. A run holds the repository's job slot, so that it does not meet a stage or a commit on the index.

use std::rc::Rc;

use atlas_core::remote_actions::{
    PullOutcome, PushOutcome, combine_with_upstream, fetch_all, force_push_with_lease, publish, pull, push,
};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use atlas_github::remote_process::Verb;

use super::{Live, actions, reload};
use crate::i18n::{n_, tr, tr_f};
use crate::remote_bar::Kind;
use crate::{activities, feed, prompts, settings};

// One run of git, shown in the bar for as long as it lasts: not while a question waits for its answer.
async fn step<T: Send + 'static>(
    live: &Live,
    kind: Kind,
    work: impl FnOnce(&Git) -> Result<T, ActionError> + Send + 'static,
) -> Result<T, ActionError> {
    let (root, cancel) = (live.root.clone(), live.cancel.clone());
    let (name, branch) = (live.name.clone(), live.shown.borrow().0.status.branch.clone());
    let verb = match kind {
        Kind::Fetch => Verb::Fetch,
        Kind::Pull => Verb::Pull,
        Kind::Push => Verb::Push,
    };
    activities::run_started(&root, &name, verb, branch.as_deref());
    let done = root.clone();
    let result = gio::spawn_blocking(move || work(&Git::new(root).with_cancel(cancel)))
        .await
        .unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly."))));
    activities::run_ended(&done);
    // Checks and a pull request follow a push: they are asked for now, and again every 20 seconds for a while, even when the push was too
    // quick to be seen in the process list.
    if verb == Verb::Push && result.is_ok() {
        crate::pulls::shared().pushed();
    }
    result
}

// The text of the toast for a run that ended well, or None when the user backed out of a question.
async fn run(live: &Rc<Live>, kind: Kind) -> Result<Option<&'static str>, ActionError> {
    let branch = live.shown.borrow().0.status.branch.clone().unwrap_or_default();
    match kind {
        Kind::Fetch => {
            step(live, kind, fetch_all).await?;
            Ok(Some(n_("Fetched every remote.")))
        }
        Kind::Pull => match step(live, kind, pull).await? {
            PullOutcome::Done => Ok(Some(n_("Pulled."))),
            PullOutcome::Diverged => {
                let Some(how) = prompts::combine(&live.ui, &branch).await else { return Ok(None) };
                if live.cancel.is_cancelled() {
                    return Ok(None);
                }
                step(live, kind, move |git| combine_with_upstream(git, how)).await?;
                Ok(Some(n_("Pulled.")))
            }
        },
        Kind::Push => match step(live, kind, push).await? {
            PushOutcome::Done => Ok(Some(n_("Pushed."))),
            PushOutcome::NeedsRemote(remotes) => {
                let Some(remote) = prompts::remote(&live.ui, &branch, &remotes).await else { return Ok(None) };
                if live.cancel.is_cancelled() {
                    return Ok(None);
                }
                step(live, kind, move |git| publish(git, &remote)).await?;
                Ok(Some(n_("Published.")))
            }
            PushOutcome::Rewritten => {
                if !settings::shared().allow_force_push() {
                    return Err(ActionError::refused(tr_f!(
                        "{branch} was rewritten here, so pushing it needs a force push, which is off. Turn on \"Allow force push\" in Settings, then push again.",
                        branch = branch
                    )));
                }
                if !prompts::force(&live.ui, &branch).await || live.cancel.is_cancelled() {
                    return Ok(None);
                }
                step(live, kind, force_push_with_lease).await?;
                Ok(Some(n_("Pushed with force.")))
            }
        },
    }
}

pub(super) fn start(live: &Rc<Live>, kind: Kind) {
    if live.cancel.is_cancelled() {
        return;
    }
    if live.working.get() {
        live.ui.toast(&tr("Another action is running in this repository. Try again when it is done."));
        return;
    }
    live.working.set(true);
    live.view.set_syncing(Some(kind));
    if live.failure.replace(None).is_some() {
        feed::poke();
    }
    let live = live.clone();
    glib::spawn_future_local(async move {
        let outcome = run(&live, kind).await;
        live.working.set(false);
        live.view.set_syncing(None);
        match outcome {
            Ok(Some(text)) => live.ui.toast(&tr(text)),
            Ok(None) => {}
            // The window was closed.
            Err(error) if error.is_cancelled() => return,
            Err(error) => {
                live.failure.replace(Some(super::remote::short_failure(&error.message())));
                feed::poke();
                let title = match kind {
                    Kind::Fetch => tr("Could not fetch"),
                    Kind::Pull => tr("Could not pull"),
                    Kind::Push => tr("Could not push"),
                };
                prompts::failed(&live.ui, &title, &error.message(), error.output().as_deref());
            }
        }
        reload(&live);
        actions::pump(&live);
    });
}

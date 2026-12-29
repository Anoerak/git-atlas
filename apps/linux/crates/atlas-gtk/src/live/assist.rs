//! The assistant of the commit box: the staged changes go to the tool the person chose after they agreed, and the reply becomes the
//! message. Only the diff and a few commit subjects leave the computer; lock files and files that may hold secrets stay out.

use std::rc::Rc;

use adw::prelude::*;
use atlas_core::assist_prompt::clean_commit_message;
use atlas_core::assist_run::{AssistConfig, AssistError, Provider, run_assistant};
use atlas_core::assist_staged::prepare_commit_message;
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::Live;
use crate::i18n::{tr, tr_f};
use crate::window::Ui;

/// The tool the settings name.
pub(crate) fn config() -> AssistConfig {
    let settings = crate::settings::shared();
    let id = settings.assist_provider();
    AssistConfig {
        provider: Provider::from_id(&id),
        tool_path: settings.assist_path(&id),
        model: settings.assist_model(&id),
        command: settings.assist_command(),
    }
}

/// What the person said to a question about sending: no, yes, or yes and stop asking.
enum Answer {
    No,
    Yes,
    YesAlways,
}

async fn consent(ui: &Ui, heading: &str, body: &str) -> Answer {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response("no", &tr("Cancel"));
    dialog.add_response("yes", &tr("Send"));
    dialog.add_response("always", &tr("Send, and do not ask again"));
    dialog.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("yes"));
    dialog.set_close_response("no");
    match dialog.choose_future(Some(&ui.window)).await.as_str() {
        "yes" => Answer::Yes,
        "always" => Answer::YesAlways,
        _ => Answer::No,
    }
}

/// Asks first, when the settings say so. False when the person said no.
pub(crate) async fn agreed(ui: &Ui, heading: &str, text: &str) -> bool {
    let settings = crate::settings::shared();
    if !settings.assist_confirm() {
        return true;
    }
    match consent(ui, heading, text).await {
        Answer::No => false,
        Answer::Yes => true,
        Answer::YesAlways => {
            settings.set_assist_confirm(false);
            let _ = settings.save();
            true
        }
    }
}

pub(super) fn write_message(live: &Rc<Live>, amend: bool) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let commit_box = live.view.changes.commit_box();
        if commit_box.writing() {
            return;
        }
        let config = config();
        commit_box.set_writing(true);
        let outcome = write(&live, &config, amend).await;
        commit_box.set_writing(false);
        match outcome {
            Ok(Some(message)) => commit_box.set_message(&message),
            Ok(None) => {}
            Err(Said::Short(text)) => live.ui.toast(&text),
            Err(Said::Failed(text)) => {
                crate::prompts::failed(&live.ui, &tr("The assistant could not write the message"), &text, None)
            }
        }
    });
}

enum Said {
    Short(String),
    Failed(String),
}

async fn write(live: &Rc<Live>, config: &AssistConfig, amend: bool) -> Result<Option<String>, Said> {
    let (root, cancel, destination) = (live.root.clone(), live.cancel.clone(), config.destination());
    let prepared =
        gio::spawn_blocking(move || prepare_commit_message(&Git::new(root).with_cancel(cancel), amend, &destination))
            .await;
    if live.cancel.is_cancelled() {
        return Ok(None);
    }
    let job = match prepared.unwrap_or_else(|_| Err(ActionError::refused(tr("The action stopped unexpectedly.")))) {
        Ok(job) => job,
        Err(error) if error.is_cancelled() => return Ok(None),
        Err(error) => return Err(Said::Short(error.message())),
    };
    if !agreed(&live.ui, &tr_f!("Send the staged changes to {who}?", who = config.who()), &job.consent).await
        || live.cancel.is_cancelled()
    {
        return Ok(None);
    }
    let (config, cancel, prompt) = (config.clone(), live.cancel.clone(), job.prompt);
    let reply = gio::spawn_blocking(move || run_assistant(&config, &prompt, Some(&cancel))).await;
    match reply.unwrap_or_else(|_| Err(AssistError::Failed(tr("The action stopped unexpectedly.")))) {
        Ok(reply) => {
            let message = clean_commit_message(&reply);
            if message.is_empty() {
                Err(Said::Short(tr("The assistant sent no message. Try again.")))
            } else {
                Ok(Some(message))
            }
        }
        Err(AssistError::Cancelled) => Ok(None),
        Err(error @ (AssistError::NotInstalled(_) | AssistError::TimedOut(_) | AssistError::Empty(_))) => {
            Err(Said::Short(error.message()))
        }
        Err(error) => Err(Said::Failed(error.message())),
    }
}

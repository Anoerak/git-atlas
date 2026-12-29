//! The Write button of the form of a new pull request: the changes of the branch go to the tool the person chose after they agreed, and
//! the title, the description, the labels and the milestone it suggests are put in the form for them to read and change.

use std::rc::Rc;

use atlas_core::Git;
use atlas_core::assist_run::{AssistError, run_assistant};
use atlas_github::assist_pull::{PullDraft, PullTextRequest, parse_pull_text, prepare_pull_text};
use gtk::{gio, glib, prelude::*};

use super::Live;
use super::assist::{agreed, config};
use crate::conversation::form::Form;
use crate::i18n::{tr, tr_f};

/// What the form offers, and the fields the suggestion goes into.
pub(super) struct Target {
    pub branch: String,
    pub remote: String,
    pub bases: Vec<String>,
    pub base: gtk::DropDown,
    pub template: Option<String>,
    /// (name, description) of the labels the person may set; empty when they may not.
    pub labels: Vec<(String, String)>,
    pub chips: Vec<gtk::ToggleButton>,
    pub milestones: Vec<String>,
    pub milestone: Option<gtk::DropDown>,
    pub title: gtk::Entry,
    pub buffer: gtk::TextBuffer,
}

impl Target {
    fn put(&self, draft: &PullDraft) {
        self.title.set_text(&draft.title);
        self.buffer.set_text(&draft.body);
        for ((name, _), chip) in self.labels.iter().zip(&self.chips) {
            chip.set_active(draft.labels.contains(name));
        }
        if let Some(picker) = &self.milestone {
            let at =
                draft.milestone.as_ref().and_then(|title| self.milestones.iter().position(|offered| offered == title));
            picker.set_selected(at.map_or(0, |index| index as u32 + 1));
        }
    }
}

pub(super) fn write(live: &Rc<Live>, form: &Form, button: &gtk::Button, target: Rc<Target>) {
    let (live, form, button) = (live.clone(), form.clone(), button.clone());
    glib::spawn_future_local(async move {
        let config = config();
        form.busy();
        button.set_sensitive(false);
        let outcome = ask(&live, &config, &target).await;
        button.set_sensitive(true);
        match outcome {
            Ok(Some(draft)) => {
                target.put(&draft);
                form.idle();
            }
            Ok(None) => form.idle(),
            Err(text) => form.fail(&text),
        }
    });
}

async fn ask(
    live: &Rc<Live>,
    config: &atlas_core::assist_run::AssistConfig,
    target: &Target,
) -> Result<Option<PullDraft>, String> {
    let base = target.bases.get(target.base.selected() as usize).cloned().unwrap_or_default();
    let (root, cancel, destination) = (live.root.clone(), live.cancel.clone(), config.destination());
    let (branch, remote, template, labels, milestones) = (
        target.branch.clone(),
        target.remote.clone(),
        target.template.clone(),
        target.labels.clone(),
        target.milestones.clone(),
    );
    let prepared = gio::spawn_blocking(move || {
        let request = PullTextRequest {
            remote: &remote,
            base: &base,
            branch: &branch,
            template: template.as_deref(),
            labels: &labels,
            milestones: &milestones,
            to: &destination,
        };
        prepare_pull_text(&Git::new(root).with_cancel(cancel), &request)
    })
    .await
    .unwrap_or_else(|_| Err(tr("Reading the branch stopped unexpectedly.")))?;
    if live.cancel.is_cancelled()
        || !agreed(&live.ui, &tr_f!("Send the changes of this branch to {who}?", who = config.who()), &prepared.consent)
            .await
    {
        return Ok(None);
    }
    let (config, cancel, prompt) = (config.clone(), live.cancel.clone(), prepared.prompt);
    let reply = gio::spawn_blocking(move || run_assistant(&config, &prompt, Some(&cancel)))
        .await
        .unwrap_or_else(|_| Err(AssistError::Failed(tr("The action stopped unexpectedly."))));
    match reply {
        Ok(reply) => {
            let labels: Vec<String> = target.labels.iter().map(|(name, _)| name.clone()).collect();
            parse_pull_text(&reply, &labels, &target.milestones).map(Some)
        }
        Err(AssistError::Cancelled) => Ok(None),
        Err(error) => Err(error.message()),
    }
}

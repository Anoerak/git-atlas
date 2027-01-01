//! The form of a new pull request and the call it ends in: the pull request first, then the labels, the people and the milestone,
//! each its own request, so that one that is refused leaves the pull request made and is said afterwards.

use std::rc::Rc;

use adw::prelude::*;
use atlas_github::pull_start::{Extra, default_body, default_title, partial_note, typed_names};
use atlas_github::pull_start_read::StartFacts;
use atlas_github::pull_write::{CreatedPull, NewPull, add_assignees, add_labels, create_pull, set_milestone};
use atlas_github::repo_choices::RepoChoices;
use atlas_github::{Client, GitHubError};
use gtk::{gio, glib};

use super::Live;
use super::assist_pull::{self, Target};
use crate::conversation::form::{Form, caption, text_area, text_of};
use crate::github;
use crate::i18n::{n_, tr, tr_f};

pub(super) struct Setup {
    pub branch: String,
    pub facts: StartFacts,
    pub choices: RepoChoices,
    pub bases: Vec<String>,
    /// How many commits the branch has over the first base.
    pub ahead: usize,
}

/// What is set after the pull request is made: only for those who may triage.
#[derive(Default, Clone)]
struct Extras {
    labels: Vec<String>,
    assignees: Vec<String>,
    milestone: Option<i64>,
}

struct Opened {
    made: CreatedPull,
    /// What of the extras was refused, in the host's words.
    note: Option<String>,
}

fn job(client: &Client, repo: &str, new: &NewPull, extras: &Extras) -> Result<Opened, GitHubError> {
    let made = create_pull(client, repo, new)?;
    let mut refused: Vec<(Extra, String)> = Vec::new();
    let mut attempt = |what: Extra, result: Result<(), GitHubError>| {
        if let Err(error) = result {
            refused.push((what, error.message()));
        }
    };
    if !extras.labels.is_empty() {
        attempt(Extra::Labels, add_labels(client, repo, made.number, &extras.labels));
    }
    if !extras.assignees.is_empty() {
        attempt(Extra::Assignees, add_assignees(client, repo, made.number, &extras.assignees));
    }
    if let Some(milestone) = extras.milestone {
        attempt(Extra::Milestone, set_milestone(client, repo, made.number, Some(milestone)));
    }
    Ok(Opened { made, note: partial_note(&refused) })
}

fn run(repo: String, new: NewPull, extras: Extras, done: impl FnOnce(Result<Opened, String>) + 'static) {
    let Some(link) = github::session().link() else {
        return done(Err(tr_f!("Sign in to {service} first.", service = atlas_github::hosts::service())));
    };
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || link.client().and_then(|client| job(&client, &repo, &new, &extras)))
            .await
            .unwrap_or_else(|_| Err(GitHubError::Api(tr("The pull request stopped unexpectedly."))));
        match result {
            Ok(opened) => done(Ok(opened)),
            Err(GitHubError::Rejected) => {
                github::session().reject();
                done(Err(GitHubError::Rejected.message()));
            }
            Err(error) => done(Err(error.message())),
        }
    });
}

pub(super) fn open(live: &Rc<Live>, setup: Setup) {
    let Setup { branch, facts, choices, bases, ahead } = setup;
    let form = Form::new(n_("Open a pull request"), n_("Create"), false, 640);
    form.add(&caption(&tr_f!(
        "{head} on {remote}, a branch of {repo}",
        head = facts.head,
        remote = facts.remote,
        repo = facts.repo
    )));
    let title = gtk::Entry::builder()
        .text(default_title(&branch, &facts.subject, ahead))
        .max_length(256)
        .placeholder_text(tr("Title"))
        .build();
    let (area, buffer) = text_area(&default_body(facts.template.as_deref(), &facts.body, ahead), 200, true);
    let write = gtk::Button::builder()
        .child(&adw::ButtonContent::builder().label(tr("Write")).icon_name("document-edit-symbolic").build())
        .tooltip_text(tr("Write the title, the description and the labels with the assistant. Replaces what is here."))
        .build();
    write.set_visible(crate::settings::shared().assist_enabled());
    crate::settings::shared().bind_property("assist-enabled", &write, "visible").sync_create().build();
    title.set_hexpand(true);
    let title_line = gtk::Box::builder().spacing(8).build();
    title_line.append(&title);
    title_line.append(&write);
    form.add(&title_line);
    form.add(&caption(n_("Description (markdown)")));
    form.add(&area);
    let names: Vec<&str> = bases.iter().map(String::as_str).collect();
    let base = gtk::DropDown::from_strings(&names);
    let draft = gtk::CheckButton::builder().label(tr("Create as a draft")).build();
    let line = gtk::Box::builder().spacing(12).build();
    line.append(&gtk::Label::builder().label(tr("Into")).css_classes(["convo-dim"]).build());
    line.append(&base);
    line.append(&draft);
    form.add(&line);

    let mut label_buttons: Vec<gtk::ToggleButton> = Vec::new();
    let mut milestone_choice: Option<(gtk::DropDown, Vec<i64>)> = None;
    let assignees = gtk::Entry::builder().placeholder_text(tr("user names, separated by commas or spaces")).build();
    if choices.can_triage() {
        if !choices.labels.is_empty() {
            form.add(&caption(n_("Labels")));
            let chips = gtk::FlowBox::builder()
                .selection_mode(gtk::SelectionMode::None)
                .column_spacing(4)
                .row_spacing(4)
                .max_children_per_line(30)
                .homogeneous(false)
                .focusable(false)
                .build();
            for label in &choices.labels {
                let chip = gtk::ToggleButton::builder()
                    .label(&label.label.name)
                    .tooltip_text(&label.description)
                    .css_classes(["flat", "convo-pick"])
                    .build();
                chips.append(&chip);
                // The button takes the keyboard, not the box around it, so that Tab and Space reach it.
                if let Some(holder) = chip.parent() {
                    holder.set_focusable(false);
                }
                label_buttons.push(chip);
            }
            form.add(
                &gtk::ScrolledWindow::builder()
                    .child(&chips)
                    .max_content_height(88)
                    .propagate_natural_height(true)
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .build(),
            );
        }
        if !choices.milestones.is_empty() {
            let none = tr("No milestone");
            let titles: Vec<&str> = std::iter::once(none.as_str())
                .chain(choices.milestones.iter().map(|milestone| milestone.title.as_str()))
                .collect();
            let picker = gtk::DropDown::from_strings(&titles);
            let milestone_line = gtk::Box::builder().spacing(12).build();
            milestone_line.append(&gtk::Label::builder().label(tr("Milestone")).css_classes(["convo-dim"]).build());
            milestone_line.append(&picker);
            form.add(&milestone_line);
            milestone_choice = Some((picker, choices.milestones.iter().map(|milestone| milestone.number).collect()));
        }
        form.add(&caption(n_("Assignees")));
        form.add(&assignees);
    }

    let writer = Rc::new(Target {
        branch: branch.clone(),
        remote: facts.remote.clone(),
        bases: bases.clone(),
        base: base.clone(),
        template: facts.template.clone(),
        labels: if choices.can_triage() {
            choices.labels.iter().map(|label| (label.label.name.clone(), label.description.clone())).collect()
        } else {
            Vec::new()
        },
        chips: label_buttons.clone(),
        milestones: if choices.can_triage() {
            choices.milestones.iter().map(|milestone| milestone.title.clone()).collect()
        } else {
            Vec::new()
        },
        milestone: milestone_choice.as_ref().map(|(picker, _)| picker.clone()),
        title: title.clone(),
        buffer: buffer.clone(),
    });
    write.connect_clicked({
        let (live, form) = (Rc::downgrade(live), form.clone());
        move |button| {
            if let Some(live) = live.upgrade() {
                assist_pull::write(&live, &form, button, writer.clone());
            }
        }
    });
    let (repo, head, labels_of, live_in) = (
        facts.repo.clone(),
        facts.head.clone(),
        choices.labels.iter().map(|label| label.label.name.clone()).collect::<Vec<_>>(),
        Rc::downgrade(live),
    );
    form.on_accept(move |form| {
        let new_title = title.text().trim().to_string();
        if new_title.is_empty() {
            return form.fail(n_("The title is empty."));
        }
        let chosen_base = bases.get(base.selected() as usize).cloned().unwrap_or_default();
        let new = NewPull {
            title: new_title,
            body: text_of(&buffer),
            head: head.clone(),
            base: chosen_base,
            draft: draft.is_active(),
        };
        let extras = Extras {
            labels: labels_of
                .iter()
                .zip(&label_buttons)
                .filter(|(_, chip)| chip.is_active())
                .map(|(name, _)| name.clone())
                .collect(),
            assignees: typed_names(&assignees.text().replace(' ', ",")),
            milestone: milestone_choice.as_ref().and_then(|(picker, numbers)| {
                (picker.selected() as usize).checked_sub(1).and_then(|at| numbers.get(at).copied())
            }),
        };
        form.busy();
        let (form, live_in) = (form.clone(), live_in.clone());
        run(repo.clone(), new, extras, move |result| match result {
            Ok(opened) => {
                form.finish(Ok(()));
                if let Some(live) = live_in.upgrade() {
                    let number = opened.made.number;
                    let text = match &opened.note {
                        Some(note) => tr_f!("Opened #{number}, but {note}", number = number, note = note),
                        None => tr_f!("Opened #{number}", number = number),
                    };
                    live.ui.toast_with_link(&text, &tr("Open"), &opened.made.url);
                }
                crate::pulls::shared().refresh();
            }
            Err(text) => form.finish(Err(text)),
        });
    });
    form.present(&live.ui.window);
}

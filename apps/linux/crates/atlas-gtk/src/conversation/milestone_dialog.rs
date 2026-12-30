//! The milestone of a pull request: one of the open milestones of the repository, or none.

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_write::set_milestone;
use gtk::prelude::*;

use super::form::{Form, caption};
use super::writes::Writes;
use crate::i18n::{n_, tr};

pub fn open(writes: &Writes, actions: &PullActions) {
    let form = Form::new(n_("Milestone"), n_("Apply"), false, 420);
    let current = actions.milestone.as_ref().map(|milestone| milestone.number);
    // The milestone it has is shown even when it is closed and so not listed.
    let unlisted = actions
        .milestone
        .iter()
        .filter(|milestone| !actions.milestones.iter().any(|known| known.number == milestone.number));
    let choices: Vec<(Option<i64>, String)> = std::iter::once((None, tr("No milestone").to_string()))
        .chain(
            unlisted
                .chain(actions.milestones.iter())
                .map(|milestone| (Some(milestone.number), milestone.title.clone())),
        )
        .collect();
    if choices.len() == 1 {
        form.add(&caption(n_("This repository has no open milestones.")));
    }
    let list = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
    let mut buttons: Vec<gtk::CheckButton> = Vec::new();
    for (number, title) in &choices {
        let button = gtk::CheckButton::builder().label(title).active(*number == current).build();
        if let Some(first) = buttons.first() {
            button.set_group(Some(first));
        }
        list.append(&button);
        buttons.push(button);
    }
    form.add(
        &gtk::ScrolledWindow::builder()
            .child(&list)
            .min_content_height(120)
            .max_content_height(320)
            .propagate_natural_height(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build(),
    );
    let numbers: Vec<Option<i64>> = choices.iter().map(|(number, _)| *number).collect();
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let chosen =
            numbers.iter().zip(&buttons).find(|(_, button)| button.is_active()).map_or(current, |(number, _)| *number);
        if chosen == current {
            return form.finish(Ok(()));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Changing the milestone"),
            move |client, repo, number| set_milestone(client, repo, number, chosen),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

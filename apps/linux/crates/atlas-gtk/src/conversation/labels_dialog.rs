//! The labels of a pull request: the labels of the repository as a list of boxes to tick, narrowed by what is typed above it.

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_conversation::PullLabel;
use atlas_github::pull_write::{add_labels, remove_label};
use gtk::prelude::*;

use super::form::{Form, caption};
use super::header::chip;
use super::writes::Writes;
use crate::i18n::{n_, tr, tr_f};

pub fn open(writes: &Writes, current: &[PullLabel], actions: &PullActions) {
    let form = Form::new(n_("Labels"), n_("Apply"), false, 460);
    if actions.repo_labels.is_empty() && current.is_empty() {
        form.add(&caption(&tr_f!(
            "This repository has no labels, or {service} did not list them.",
            service = atlas_github::hosts::service()
        )));
    }
    let search = gtk::SearchEntry::builder().placeholder_text(tr("Filter the labels")).build();
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build();
    let mut rows: Vec<(String, gtk::CheckButton, gtk::ListBoxRow)> = Vec::new();
    // GitHub lists the first hundred labels of a repository: a label of the pull request beyond them is still shown, so it can be taken off.
    let unlisted =
        current.iter().filter(|label| !actions.repo_labels.iter().any(|known| known.label.name == label.name));
    let entries: Vec<(PullLabel, String)> = unlisted
        .map(|label| (label.clone(), String::new()))
        .chain(actions.repo_labels.iter().map(|known| (known.label.clone(), known.description.clone())))
        .collect();
    for (label, description) in &entries {
        let name = label.name.clone();
        let tick = gtk::CheckButton::builder()
            .active(current.iter().any(|label| label.name == name))
            .valign(gtk::Align::Center)
            .build();
        let line = gtk::Box::builder().spacing(10).margin_top(6).margin_bottom(6).margin_start(8).margin_end(8).build();
        line.append(&tick);
        line.append(&chip(label));
        if !description.is_empty() {
            line.append(
                &gtk::Label::builder()
                    .label(description)
                    .xalign(0.0)
                    .hexpand(true)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .css_classes(["convo-dim"])
                    .build(),
            );
        }
        let row = gtk::ListBoxRow::builder().child(&line).activatable(true).build();
        let toggled = tick.clone();
        row.connect_activate(move |_| toggled.set_active(!toggled.is_active()));
        list.append(&row);
        rows.push((name.to_lowercase(), tick, row));
    }
    let shown = rows.iter().map(|(name, _, row)| (name.clone(), row.clone())).collect::<Vec<_>>();
    search.connect_search_changed(move |entry| {
        let wanted = entry.text().to_lowercase();
        for (name, row) in &shown {
            row.set_visible(wanted.is_empty() || name.contains(&wanted));
        }
    });
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .min_content_height(300)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    form.add(&search);
    form.add(&scroll);
    let (was, names) = (
        current.iter().map(|label| label.name.clone()).collect::<Vec<_>>(),
        entries.iter().map(|(label, _)| label.name.clone()).collect::<Vec<_>>(),
    );
    let writes_in = writes.clone();
    form.on_accept(move |form| {
        let wanted: Vec<String> = names
            .iter()
            .zip(&rows)
            .filter(|(_, (_, tick, _))| tick.is_active())
            .map(|(name, _)| name.clone())
            .collect();
        let add: Vec<String> = wanted.iter().filter(|name| !was.contains(name)).cloned().collect();
        let remove: Vec<String> = was.iter().filter(|name| !wanted.contains(name)).cloned().collect();
        if add.is_empty() && remove.is_empty() {
            return form.finish(Ok(()));
        }
        form.busy();
        let form = form.clone();
        writes_in.run(
            n_("Changing the labels"),
            move |client, repo, number| {
                if !add.is_empty() {
                    add_labels(client, repo, number, &add)?;
                }
                remove.iter().try_for_each(|label| remove_label(client, repo, number, label))
            },
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

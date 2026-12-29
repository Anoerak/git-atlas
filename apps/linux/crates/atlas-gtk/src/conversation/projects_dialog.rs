//! The projects of a pull request: the ones it is in and the open ones it can be added to, as ticks. They are read when the dialog
//! opens and apart from the page, because a token without the project scope is refused them, and the page must not go with them.

use std::cell::RefCell;
use std::rc::Rc;

use atlas_github::pull_projects::{
    Change, ProjectItem, PullProjects, change_projects, fetch_pull_projects, looks_like_missing_scope,
};
use gtk::prelude::*;

use super::form::{Form, caption};
use super::writes::Writes;
use crate::i18n::{n_, tr, tr_f};

/// What the dialog needs once the projects are read: the ticks and what each one stands for.
struct Rows {
    content_id: String,
    /// A project the pull request is in: its item, and the tick that says it stays.
    kept: Vec<(ProjectItem, gtk::CheckButton)>,
    /// A project it can be added to: its id and name, and the tick that says it is.
    offered: Vec<(String, String, gtk::CheckButton)>,
}

fn line(tick: &gtk::CheckButton, title: &str, note: &str) -> gtk::ListBoxRow {
    let line = gtk::Box::builder().spacing(10).margin_top(6).margin_bottom(6).margin_start(8).margin_end(8).build();
    line.append(tick);
    line.append(
        &gtk::Label::builder().label(title).xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).build(),
    );
    if !note.is_empty() {
        line.append(&gtk::Label::builder().label(note).css_classes(["convo-dim"]).build());
    }
    let row = gtk::ListBoxRow::builder().child(&line).activatable(true).build();
    let toggled = tick.clone();
    row.connect_activate(move |_| {
        if toggled.is_sensitive() {
            toggled.set_active(!toggled.is_active());
        }
    });
    row
}

fn list_of(read: &PullProjects) -> (gtk::ListBox, Rows) {
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build();
    let mut rows = Rows { content_id: read.content_id.clone(), kept: Vec::new(), offered: Vec::new() };
    for item in &read.items {
        let tick = gtk::CheckButton::builder().active(true).valign(gtk::Align::Center).build();
        if !item.project.can_update {
            tick.set_sensitive(false);
            tick.set_tooltip_text(Some(&tr("You cannot change this project.")));
        }
        list.append(&line(&tick, &item.project.title, item.status.as_deref().unwrap_or("")));
        rows.kept.push((item.clone(), tick));
    }
    for project in &read.offered {
        let tick = gtk::CheckButton::builder().valign(gtk::Align::Center).build();
        list.append(&line(&tick, &project.title, ""));
        rows.offered.push((project.id.clone(), project.title.clone(), tick));
    }
    (list, rows)
}

/// Why the projects could not be read, and what to do about it when it is the scope.
fn refusal(text: &str) -> gtk::Widget {
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
    column.append(
        &gtk::Label::builder()
            .label(tr("The projects could not be read."))
            .xalign(0.0)
            .css_classes(["heading"])
            .build(),
    );
    if looks_like_missing_scope(text) {
        column.append(&gtk::Label::builder().label(tr("Projects need the project scope on the token. Turn on Ask for access to Projects in Settings, under Accounts, then sign in again, or make a new token with that scope.")).wrap(true).xalign(0.0).build());
    }
    column.append(
        &gtk::Label::builder()
            .label(tr_f!("{service} said: {text}", service = atlas_github::hosts::service(), text = text))
            .wrap(true)
            .selectable(true)
            .xalign(0.0)
            .css_classes(["convo-dim"])
            .build(),
    );
    column.upcast()
}

fn clear(content: &gtk::Box) {
    while let Some(child) = content.first_child() {
        content.remove(&child);
    }
}

type Shared = Rc<RefCell<Option<Rows>>>;

/// Reads the projects and shows them. Also after a change that was partly refused, so that the ticks say what is true again and a
/// second try does not repeat what was done.
fn load(writes: &Writes, form: &Form, content: &gtk::Box, rows: &Shared) {
    form.allow(false);
    rows.replace(None);
    clear(content);
    content.append(&caption(n_("Reading the projects…")));
    let (form, content, rows) = (form.clone(), content.clone(), rows.clone());
    writes.read(fetch_pull_projects, move |result| {
        clear(&content);
        match result {
            Err(text) => content.append(&refusal(&text)),
            Ok(read) if read.items.is_empty() && read.offered.is_empty() => {
                content.append(&caption(n_(
                    "It is in no project, and the repository and its owner have no open project you can add it to.",
                )));
            }
            Ok(read) => {
                let (list, found) = list_of(&read);
                content.append(
                    &gtk::ScrolledWindow::builder()
                        .child(&list)
                        .min_content_height(300)
                        .vexpand(true)
                        .hscrollbar_policy(gtk::PolicyType::Never)
                        .build(),
                );
                rows.replace(Some(found));
                form.allow(true);
            }
        }
    });
}

pub fn open(writes: &Writes) {
    let form = Form::new(n_("Projects"), n_("Apply"), false, 460);
    // The dialog is as tall as this when it opens, before the list is there to give it a height.
    let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).vexpand(true).build();
    content.set_size_request(-1, 300);
    form.add(&content);
    let rows: Shared = Rc::default();

    let (writes_in, rows_in, content_in) = (writes.clone(), rows.clone(), content.clone());
    form.on_accept(move |form| {
        let (content_id, changes) = {
            let borrowed = rows_in.borrow();
            let Some(rows) = borrowed.as_ref() else { return };
            let removals =
                rows.kept.iter().filter(|(_, tick)| tick.is_sensitive() && !tick.is_active()).map(|(item, _)| {
                    Change::Remove {
                        project_id: item.project.id.clone(),
                        item_id: item.id.clone(),
                        title: item.project.title.clone(),
                    }
                });
            let additions = rows
                .offered
                .iter()
                .filter(|(_, _, tick)| tick.is_active())
                .map(|(id, title, _)| Change::Add { project_id: id.clone(), title: title.clone() });
            (rows.content_id.clone(), removals.chain(additions).collect::<Vec<Change>>())
        };
        if changes.is_empty() {
            return form.finish(Ok(()));
        }
        form.busy();
        let (form, writes, content, rows) = (form.clone(), writes_in.clone(), content_in.clone(), rows_in.clone());
        writes_in.run(
            n_("Changing the projects"),
            move |client, _, _| change_projects(client, &content_id, &changes),
            move |result| match result {
                Ok(()) => form.finish(Ok(())),
                Err(text) => {
                    form.fail(&text);
                    load(&writes, &form, &content, &rows);
                }
            },
        );
    });
    form.present(writes.anchor());
    load(writes, &form, &content, &rows);
}

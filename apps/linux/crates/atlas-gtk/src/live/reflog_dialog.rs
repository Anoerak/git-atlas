//! The Undo and reflog dialog: the entries of the reflog, newest first, each with what can be done with it.

use std::rc::Rc;

use adw::prelude::*;
use atlas_core::reflog::{ReflogData, ReflogEntry};
use gtk::glib;

use crate::age::{absolute_text, age_text};
use crate::i18n::{n_, tr, tr_f, trc};
use crate::window::Ui;

pub(super) enum Choice {
    Undo,
    Restore(String),
    Branch(String),
}

const NOTE: &str = n_("Git trims the reflog after 90 days, and after 30 for commits no branch reaches.");

fn subtitle(data: &ReflogData) -> String {
    match &data.branch {
        None => tr(
            "Where HEAD has been, newest first. HEAD is detached, so an entry can become a branch but the branch cannot be restored.",
        ),
        Some(branch) => tr_f!(
            "Where HEAD has been, newest first. Restore puts {branch} back to an entry, and Branch keeps one as a new branch.",
            branch = branch
        ),
    }
}

fn dim(text: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder().label(text).xalign(0.0).css_classes(["dim-label"]).build();
    for class in classes {
        label.add_css_class(class);
    }
    label
}

fn row(
    entry: &ReflogEntry,
    current: bool,
    now: i64,
    zone: &glib::TimeZone,
    choose: &Rc<dyn Fn(Choice)>,
    dialog: &adw::Dialog,
) -> gtk::Box {
    let line = gtk::Box::builder().spacing(10).css_classes(["dialog-row"]).build();
    let kind = dim(&tr(entry.kind.label()), &[]);
    kind.set_width_request(76);
    line.append(&kind);
    let text = entry.text();
    let label = gtk::Label::builder()
        .label(&if text.is_empty() { tr("No description") } else { text.clone() })
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .tooltip_text(&entry.subject)
        .build();
    line.append(&label);
    if current {
        line.append(
            &gtk::Label::builder()
                .label(trc("age", "now"))
                .css_classes(["reflog-now"])
                .valign(gtk::Align::Center)
                .build(),
        );
    } else {
        let button = |text: &str, tip: &str, choice: Choice| {
            let button = gtk::Button::builder()
                .label(tr(text))
                .tooltip_text(tr(tip))
                .valign(gtk::Align::Center)
                .css_classes(["flat"])
                .build();
            let (choose, dialog) = (choose.clone(), dialog.clone());
            let choice = std::cell::RefCell::new(Some(choice));
            button.connect_clicked(move |_| {
                if let Some(choice) = choice.borrow_mut().take() {
                    dialog.close();
                    choose(choice);
                }
            });
            button
        };
        if entry.restorable {
            line.append(&button(
                n_("Restore"),
                n_("Put the branch back to this entry"),
                Choice::Restore(entry.hash.clone()),
            ));
        }
        line.append(&button(n_("Branch"), n_("Keep this entry as a new branch"), Choice::Branch(entry.hash.clone())));
    }
    line.append(&dim(atlas_core::commit::short_hash(&entry.hash), &["monospace"]));
    let age = dim(&age_text(entry.time, now, zone, false), &[]);
    age.set_width_request(92);
    age.set_xalign(1.0);
    age.set_tooltip_text(Some(&absolute_text(entry.time, zone)));
    line.append(&age);
    line
}

pub(super) fn show(ui: &Ui, data: &ReflogData, choose: Rc<dyn Fn(Choice)>) {
    let dialog = adw::Dialog::builder().title(tr("Undo and reflog")).content_width(660).content_height(520).build();
    let close = gtk::Button::with_label(&tr("Close"));
    let undo = gtk::Button::builder()
        .label(data.undo.as_ref().map_or_else(|| tr("Undo"), |plan| plan.title.clone()))
        .css_classes(["suggested-action"])
        .sensitive(data.undo.is_some())
        .build();
    undo.set_tooltip_text(Some(
        data.undo.as_ref().map(|plan| plan.detail.as_str()).or(data.undo_reason.as_deref()).unwrap_or(""),
    ));
    let header = adw::HeaderBar::builder().show_start_title_buttons(false).show_end_title_buttons(false).build();
    header.pack_start(&close);
    header.pack_end(&undo);
    let list = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    if data.entries.is_empty() {
        let empty = dim(&tr("There is no history yet."), &[]);
        empty.set_margin_top(20);
        empty.set_margin_start(14);
        list.append(&empty);
    }
    let (now, zone) = (glib::real_time() / 1_000_000, glib::TimeZone::local());
    for (index, entry) in data.entries.iter().enumerate() {
        list.append(&row(entry, index == 0, now, &zone, &choose, &dialog));
    }
    // Tab goes from one button to the next: the scroll area does not take the focus itself.
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .focusable(false)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
    let intro = dim(&subtitle(data), &[]);
    intro.set_wrap(true);
    intro.set_margin_start(14);
    intro.set_margin_end(14);
    intro.set_margin_top(8);
    let note = dim(&tr(NOTE), &["caption"]);
    note.set_wrap(true);
    note.set_margin_start(14);
    note.set_margin_end(14);
    note.set_margin_bottom(8);
    body.append(&intro);
    body.append(&scroll);
    body.append(&note);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&body));
    dialog.set_child(Some(&view));
    let closing = dialog.clone();
    close.connect_clicked(move |_| {
        closing.close();
    });
    {
        let (dialog, choose) = (dialog.clone(), choose.clone());
        undo.connect_clicked(move |_| {
            dialog.close();
            choose(Choice::Undo);
        });
    }
    // Undo has the focus to start with, so Return undoes; it is not the default widget, which would answer Return from the row buttons too.
    if data.undo.is_some() {
        dialog.set_focus(Some(&undo));
    }
    dialog.present(Some(&ui.window));
}

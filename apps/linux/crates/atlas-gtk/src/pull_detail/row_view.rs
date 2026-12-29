//! The widgets of the inspector's rows. A row is built when the list scrolls it into view and thrown away after, so these are small.

use std::rc::Rc;

use atlas_github::pull_detail::CheckStatus;
use gtk::prelude::*;

use super::rows::{Mark, Row, Tone};
use crate::changes::row::{dir_row, plain_file_row};
use crate::details::files::Line as FileLine;
use crate::i18n::tr;
use crate::icons;
use crate::pulls::look::{ICON_SIZE, state_look};
use crate::settings::FileView;

pub type OnView = Rc<dyn Fn(FileView)>;

fn tone_class(tone: Tone) -> Option<&'static str> {
    match tone {
        Tone::Text => None,
        Tone::Muted => Some("tone-muted"),
        Tone::Passing => Some("tone-passing"),
        Tone::Failing => Some("tone-failing"),
        Tone::Running => Some("tone-running"),
        Tone::Waiting => Some("tone-waiting"),
        Tone::Merged => Some("tone-merged"),
    }
}

fn label(text: &str, classes: &[&str], tone: Tone) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .css_classes(classes.to_vec())
        .build();
    if let Some(class) = tone_class(tone) {
        label.add_css_class(class);
    }
    label
}

/// The icon of a title and the class that colours it.
fn mark_look(mark: Mark) -> (&'static str, &'static str) {
    match mark {
        Mark::State(state) => {
            let (icon, class, _) = state_look(state);
            (
                icon,
                match class {
                    "draft" => "pull-state-draft",
                    "waiting" => "pull-state-waiting",
                    "changes" => "pull-state-changes",
                    "approved" => "pull-state-approved",
                    _ => "pull-state-open",
                },
            )
        }
        Mark::Merged => (icons::BRANCH, "pull-state-merged"),
        Mark::Closed => ("window-close-symbolic", "pull-state-closed"),
        Mark::Plain => ("preferences-system-notifications-symbolic", "pull-state-open"),
    }
}

fn check_look(status: CheckStatus) -> (&'static str, Tone) {
    match status {
        CheckStatus::Passed => ("object-select-symbolic", Tone::Passing),
        CheckStatus::Failed => ("dialog-error-symbolic", Tone::Failing),
        CheckStatus::Running => ("content-loading-symbolic", Tone::Running),
        CheckStatus::Queued => ("preferences-system-time-symbolic", Tone::Muted),
    }
}

fn padded(spacing: i32) -> gtk::Box {
    gtk::Box::builder().spacing(spacing).margin_start(14).margin_end(12).build()
}

fn title(mark: Mark, title: &str, line: &str) -> gtk::Widget {
    let (icon, class) = mark_look(mark);
    let image = icons::image(icon, ICON_SIZE);
    image.add_css_class(class);
    image.set_valign(gtk::Align::Start);
    image.set_margin_top(3);
    let head = padded(8);
    head.set_margin_top(12);
    head.append(&image);
    head.append(&label(title, &["detail-title"], Tone::Text));
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).margin_bottom(4).build();
    column.append(&head);
    let sub = label(line, &["detail-line"], Tone::Muted);
    sub.set_margin_start(14 + 8 + ICON_SIZE);
    sub.set_margin_end(12);
    column.append(&sub);
    column.upcast()
}

fn fact(key: &str, text: &str, tone: Tone, mono: bool) -> gtk::Widget {
    let row = padded(8);
    row.set_margin_top(3);
    row.set_margin_bottom(3);
    let key = label(key, &["detail-key"], Tone::Muted);
    key.set_width_request(64);
    key.set_yalign(0.0);
    key.set_wrap(false);
    row.append(&key);
    let value = label(text, if mono { &["detail-value", "detail-mono"] } else { &["detail-value"] }, tone);
    value.set_hexpand(true);
    row.append(&value);
    row.upcast()
}

fn section(title: &str, note: Option<&(String, Tone)>, view: Option<FileView>, on_view: &OnView) -> gtk::Widget {
    let row = padded(8);
    row.set_margin_top(12);
    row.set_margin_bottom(2);
    let heading = label(title, &["commit-files-title"], Tone::Text);
    heading.set_wrap(false);
    row.append(&heading);
    if let Some((text, tone)) = note {
        let note = label(text, &["detail-value"], *tone);
        note.set_wrap(false);
        row.append(&note);
    }
    row.append(&gtk::Box::builder().hexpand(true).build());
    if let Some(view) = view {
        let tree = gtk::ToggleButton::builder().label(tr("Tree")).active(view == FileView::Tree).build();
        let flat = gtk::ToggleButton::builder().label(tr("List")).group(&tree).active(view == FileView::List).build();
        let modes = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        modes.append(&tree);
        modes.append(&flat);
        for (button, choice) in [(&tree, FileView::Tree), (&flat, FileView::List)] {
            let on_view = on_view.clone();
            button.connect_toggled(move |button| {
                if button.is_active() {
                    on_view(choice);
                }
            });
        }
        row.append(&modes);
    }
    row.upcast()
}

fn check(name: &str, status: CheckStatus, time: &str) -> gtk::Widget {
    let (icon, tone) = check_look(status);
    let row = padded(8);
    row.add_css_class("detail-check");
    let image = icons::image(icon, ICON_SIZE);
    if let Some(class) = tone_class(tone) {
        image.add_css_class(class);
    }
    image.set_valign(gtk::Align::Center);
    row.append(&image);
    let name = gtk::Label::builder()
        .label(name)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .tooltip_text(name)
        .build();
    row.append(&name);
    row.append(&gtk::Label::builder().label(time).css_classes(["detail-time"]).build());
    row.upcast()
}

fn note(text: &str, tone: Tone) -> gtk::Widget {
    let note = label(text, &["detail-value"], tone);
    note.set_margin_start(14);
    note.set_margin_end(12);
    note.set_margin_top(6);
    note.set_margin_bottom(6);
    note.upcast()
}

pub fn build(row: &Row, on_view: &OnView) -> gtk::Widget {
    match row {
        Row::Title { mark, title: text, line } => title(*mark, text, line),
        Row::Fact { label, text, tone, mono } => fact(&tr(label), text, *tone, *mono),
        Row::Section { title, note, view } => section(&tr(title), note.as_ref(), *view, on_view),
        Row::Check { name, status, time } => check(name, *status, time),
        Row::Note { text, tone } => note(text, *tone),
        Row::File(FileLine::Dir { name, depth, folded, additions, deletions, .. }) => {
            dir_row(name, *depth, *folded, *additions, *deletions).upcast()
        }
        Row::File(FileLine::File { file, depth, tree }) => plain_file_row(file, *depth, *tree).upcast(),
    }
}

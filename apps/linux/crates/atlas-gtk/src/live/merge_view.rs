//! The lines of the merge dialog as widgets: an icon in the colour of its tone, the text, and under it a note.

use atlas_core::merge_rows::{MergeRow, RowTone, Subtitle};
use gtk::prelude::*;

use crate::icons;

fn icon_name(row: &MergeRow) -> &'static str {
    match (row.icon, row.tone) {
        (Some("file"), _) => "text-x-generic-symbolic",
        (Some("more"), _) => "view-more-symbolic",
        (Some(_), _) => "media-record-symbolic",
        (None, RowTone::Ok) => "object-select-symbolic",
        (None, _) => "dialog-warning-symbolic",
    }
}

fn tone_class(tone: RowTone) -> &'static str {
    match tone {
        RowTone::Ok => "tone-passing",
        RowTone::Warn => "tone-running",
        RowTone::Busy | RowTone::Plain => "tone-muted",
    }
}

fn line(row: &MergeRow) -> gtk::Box {
    let line = gtk::Box::builder().spacing(8).build();
    let lead: gtk::Widget = if row.tone == RowTone::Busy {
        gtk::Spinner::builder().spinning(true).valign(gtk::Align::Start).margin_top(2).build().upcast()
    } else {
        let image = icons::image(icon_name(row), 14);
        image.set_valign(gtk::Align::Start);
        image.set_margin_top(3);
        image.add_css_class(tone_class(row.tone));
        image.upcast()
    };
    line.append(&lead);
    let text = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
    let title = gtk::Label::builder()
        .label(&row.title)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .selectable(true)
        .build();
    if row.mono {
        title.add_css_class("monospace");
    }
    text.append(&title);
    if !row.note.is_empty() {
        text.append(
            &gtk::Label::builder()
                .label(&row.note)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .css_classes(["convo-dim"])
                .build(),
        );
    }
    line.append(&text);
    line
}

/// Replaces what the column shows with these rows.
pub(super) fn fill(column: &gtk::Box, rows: &[MergeRow]) {
    while let Some(child) = column.first_child() {
        column.remove(&child);
    }
    for row in rows {
        column.append(&line(row));
    }
}

/// The line under the title: what comes in, then the lines added and removed in their colours.
pub(super) struct SubtitleView {
    pub(super) widget: gtk::Box,
    text: gtk::Label,
    added: gtk::Label,
    removed: gtk::Label,
}

impl SubtitleView {
    pub(super) fn new() -> Self {
        let widget = gtk::Box::builder().spacing(8).build();
        let text = gtk::Label::builder().xalign(0.0).wrap(true).selectable(true).css_classes(["heading"]).build();
        let added = gtk::Label::builder().css_classes(["tone-passing", "monospace"]).build();
        let removed = gtk::Label::builder().css_classes(["tone-failing", "monospace"]).build();
        for part in [&text, &added, &removed] {
            widget.append(part);
        }
        Self { widget, text, added, removed }
    }

    pub(super) fn show(&self, subtitle: &Subtitle) {
        self.widget.set_visible(!subtitle.text.is_empty());
        self.text.set_label(&subtitle.text);
        let (added, removed) =
            subtitle.lines.map_or((String::new(), String::new()), |(a, d)| (format!("+{a}"), format!("-{d}")));
        self.added.set_label(&added);
        self.added.set_visible(!added.is_empty());
        self.removed.set_label(&removed);
        self.removed.set_visible(!removed.is_empty());
    }
}

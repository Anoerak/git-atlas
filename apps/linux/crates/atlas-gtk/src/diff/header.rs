//! The top of the diff panel: what file it is, where it comes from, how many lines changed, and the buttons.

use atlas_core::commit::short_hash;
use atlas_core::diff_model::{DiffTarget, FileDiff};
use gtk::prelude::*;

use super::entries::Layout;
use crate::changes::chip::{line_stats, status_chip};
use crate::i18n::{tr, tr_f};

pub struct Header {
    pub widget: gtk::Box,
    // Shown only where the panel shares its place with something it goes back to, as the pull request panel does.
    pub back: gtk::Button,
    middle: gtk::Box,
    inline: gtk::ToggleButton,
    pub split: gtk::ToggleButton,
    pub copy: gtk::Button,
    pub close: gtk::Button,
}

fn origin(target: &DiffTarget) -> String {
    match target {
        DiffTarget::Staged(_) => tr("Staged"),
        DiffTarget::Unstaged(_) => tr("Working tree"),
        DiffTarget::Untracked(_) => tr("Untracked"),
        DiffTarget::Conflicted(_) => tr("Conflict"),
        DiffTarget::Commit { hash, .. } => tr_f!("Commit {hash}", hash = short_hash(hash)),
        DiffTarget::Remote { origin, .. } => origin.clone(),
        DiffTarget::Range { head: Some(head), .. } => tr_f!("Comparison, up to {hash}", hash = short_hash(head)),
        DiffTarget::Range { head: None, .. } => tr("Comparison with the working tree"),
    }
}

impl Header {
    pub fn new() -> Self {
        let widget = gtk::Box::builder().spacing(8).margin_start(12).margin_end(8).build();
        widget.add_css_class("diff-header");
        let middle = gtk::Box::builder().spacing(8).hexpand(true).build();
        let inline = gtk::ToggleButton::builder().label(tr("Inline")).active(true).build();
        let split = gtk::ToggleButton::builder().label(tr("Side by side")).group(&inline).build();
        let layout = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
        layout.append(&inline);
        layout.append(&split);
        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text(tr("Copy the path"))
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .build();
        let close = gtk::Button::builder()
            .icon_name("window-close-symbolic")
            .tooltip_text(tr("Close (Esc)"))
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .build();
        let back = gtk::Button::builder()
            .child(&adw::ButtonContent::builder().icon_name("go-previous-symbolic").label(tr("Conversation")).build())
            .tooltip_text(tr("Back to the conversation"))
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .visible(false)
            .build();
        widget.append(&back);
        widget.append(&middle);
        widget.append(&layout);
        widget.append(&copy);
        widget.append(&close);
        Header { widget, back, middle, inline, split, copy, close }
    }

    /// The buttons are radio buttons: the one wanted is switched on, and the other goes off with it.
    pub fn set_layout(&self, layout: Layout) {
        match layout {
            Layout::Inline => self.inline.set_active(true),
            Layout::Split => self.split.set_active(true),
        }
    }

    pub fn layout(&self) -> Layout {
        if self.split.is_active() { Layout::Split } else { Layout::Inline }
    }

    /// `diff` is None while it is being read: the counts then come from the status.
    pub fn set(&self, target: &DiffTarget, diff: Option<&FileDiff>) {
        while let Some(child) = self.middle.first_child() {
            self.middle.remove(&child);
        }
        let file = target.file();
        let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
        self.middle.append(&status_chip(file.status));
        self.middle.append(
            &gtk::Label::builder()
                .label(name)
                .css_classes(["heading"])
                .ellipsize(gtk::pango::EllipsizeMode::Middle)
                .build(),
        );
        let place = match &file.old_path {
            Some(old) => tr_f!("from {old}", old = old),
            None => folder.to_string(),
        };
        if !place.is_empty() {
            self.middle.append(
                &gtk::Label::builder()
                    .label(place)
                    .css_classes(["dim-label"])
                    .ellipsize(gtk::pango::EllipsizeMode::Start)
                    .build(),
            );
        }
        self.middle.append(&gtk::Label::builder().label(origin(target)).css_classes(["origin-chip"]).build());
        let (additions, deletions) = match diff {
            Some(diff) => (Some(diff.additions), Some(diff.deletions)),
            None => (file.additions, file.deletions),
        };
        if let Some(stats) = line_stats(additions, deletions) {
            self.middle.append(&stats);
        }
    }
}

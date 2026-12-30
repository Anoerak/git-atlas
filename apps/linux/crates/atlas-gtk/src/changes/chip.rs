//! The small marks of a file row: the letter for what happened to it, and its added and removed line counts.

use atlas_core::status::ChangeStatus;
use gtk::prelude::*;

fn class(status: ChangeStatus) -> &'static str {
    match status {
        ChangeStatus::M | ChangeStatus::T => "modified",
        ChangeStatus::A | ChangeStatus::U => "added",
        ChangeStatus::D | ChangeStatus::X => "removed",
        ChangeStatus::R | ChangeStatus::C => "moved",
    }
}

fn letter(status: ChangeStatus) -> &'static str {
    match status {
        ChangeStatus::M => "M",
        ChangeStatus::A => "A",
        ChangeStatus::D => "D",
        ChangeStatus::R => "R",
        ChangeStatus::C => "C",
        ChangeStatus::T => "T",
        ChangeStatus::U => "U",
        ChangeStatus::X => "!",
    }
}

pub fn status_chip(status: ChangeStatus) -> gtk::Label {
    gtk::Label::builder()
        .label(letter(status))
        .css_classes(["status-chip", class(status)])
        .valign(gtk::Align::Center)
        .build()
}

/// `+n` and `\u{2212}n`, each shown only when it is not zero. None when there is nothing to show.
pub fn line_stats(additions: Option<u32>, deletions: Option<u32>) -> Option<gtk::Box> {
    let parts: Vec<(String, &str)> = [(additions, "+", "stat-added"), (deletions, "\u{2212}", "stat-removed")]
        .into_iter()
        .filter_map(|(count, sign, class)| count.filter(|n| *n > 0).map(|n| (format!("{sign}{n}"), class)))
        .collect();
    if parts.is_empty() {
        return None;
    }
    let row = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
    for (text, class) in parts {
        row.append(&gtk::Label::builder().label(text).css_classes(["line-stat", class]).build());
    }
    Some(row)
}

//! The pieces the dialogs of a plan share: a headline that says whether the move is safe, a note, and a short list.

use crate::i18n::tr_f;
use gtk::prelude::*;

pub(super) fn note(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).selectable(true).css_classes(["convo-dim"]).build()
}

/// `ok` colours the strong part as passing, otherwise as failing; `detail` follows after a dash-free colon.
pub(super) fn headline(ok: bool, strong: &str, detail: &str) -> gtk::Label {
    let text = if detail.is_empty() { strong.to_string() } else { format!("{strong}: {detail}") };
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .selectable(true)
        .css_classes([if ok { "tone-passing" } else { "tone-failing" }, "heading"])
        .build()
}

/// A heading and rows of text under it, in a column. `rows` are plain text, shown as they are.
pub(super) fn list(heading: &str, rows: &[String], more: usize) -> gtk::Box {
    let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).build();
    column.append(&gtk::Label::builder().label(heading).xalign(0.0).wrap(true).css_classes(["heading"]).build());
    for row in rows {
        column.append(
            &gtk::Label::builder()
                .label(row)
                .xalign(0.0)
                .wrap(true)
                .selectable(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(60)
                .css_classes(["monospace"])
                .build(),
        );
    }
    if more > 0 {
        column.append(&note(&tr_f!("and {more} more", more = more)));
    }
    column
}

/// The commits of a plan as rows: a short hash and the subject.
pub(super) fn commit_rows(commits: &[atlas_core::move_plan::PlanCommit]) -> Vec<String> {
    commits
        .iter()
        .map(|commit| format!("{} {}", atlas_core::commit::short_hash(&commit.hash), commit.subject))
        .collect()
}

//! One row of the diff list. Text wraps rather than scrolls sideways, as in the macOS panel, and a tab shows as four spaces.

use atlas_core::diff_model::{DiffLine, DiffLineKind};
use gtk::prelude::*;

use super::entries::Entry;
use crate::i18n::tr;

const INLINE_NUMBER: i32 = 46;
const SPLIT_NUMBER: i32 = 40;

fn class(kind: DiffLineKind) -> &'static str {
    match kind {
        DiffLineKind::Added => "diff-added",
        DiffLineKind::Removed => "diff-removed",
        DiffLineKind::Conflict => "diff-conflict",
        DiffLineKind::Note => "diff-note",
        DiffLineKind::Context => "diff-context",
    }
}

fn sign(kind: DiffLineKind) -> &'static str {
    match kind {
        DiffLineKind::Added => "+",
        DiffLineKind::Removed => "\u{2212}",
        _ => "",
    }
}

fn number(value: Option<u32>, width: i32) -> gtk::Label {
    gtk::Label::builder()
        .label(value.map(|n| n.to_string()).unwrap_or_default())
        .width_request(width)
        .xalign(1.0)
        .yalign(0.0)
        .css_classes(["diff-number", "monospace"])
        .build()
}

fn text(line: &DiffLine) -> gtk::Label {
    // An empty line keeps its height.
    let shown = if line.text.is_empty() { " ".to_string() } else { line.text.replace('\t', "    ") };
    gtk::Label::builder()
        .label(shown)
        .xalign(0.0)
        .yalign(0.0)
        .hexpand(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .css_classes(["diff-text", "monospace"])
        .build()
}

fn inline(line: &DiffLine) -> gtk::Box {
    let row = gtk::Box::builder().css_classes(["diff-line", class(line.kind)]).build();
    row.append(&number(line.old_number, INLINE_NUMBER));
    row.append(&number(line.new_number, INLINE_NUMBER));
    row.append(
        &gtk::Label::builder()
            .label(sign(line.kind))
            .width_request(18)
            .yalign(0.0)
            .css_classes(["diff-sign", "monospace"])
            .build(),
    );
    row.append(&text(line));
    row
}

// One half of a side by side row: the number on its own side, and an empty half when the other side has a line the file lacks here.
fn half(line: Option<&DiffLine>, right: bool) -> gtk::Box {
    let half = gtk::Box::builder().hexpand(true).css_classes(["diff-line", "diff-half"]).build();
    match line {
        Some(line) => {
            half.add_css_class(class(line.kind));
            half.append(&number(if right { line.new_number } else { line.old_number }, SPLIT_NUMBER));
            half.append(&text(line));
        }
        None => {
            half.add_css_class("diff-empty");
            half.append(&number(None, SPLIT_NUMBER));
            half.append(&gtk::Box::builder().hexpand(true).build());
        }
    }
    half
}

pub fn build(entry: &Entry) -> gtk::Widget {
    match entry {
        Entry::Hunk(header) => {
            let label = gtk::Label::builder()
                .label(header)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .css_classes(["diff-hunk", "monospace"])
                .build();
            label.upcast()
        }
        Entry::Line(line) => inline(line).upcast(),
        Entry::Pair(pair) => {
            let row = gtk::Box::builder().homogeneous(true).build();
            row.append(&half(pair.left.as_ref(), false));
            row.append(&half(pair.right.as_ref(), true));
            row.upcast()
        }
        Entry::Truncated => gtk::Label::builder()
            .label(tr("The file has more lines than the panel shows."))
            .xalign(0.0)
            .css_classes(["diff-hunk"])
            .build()
            .upcast(),
    }
}

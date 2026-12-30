//! The rows of the sidebar: a ref with what it is ahead of or behind, and a stash.

use atlas_core::pins::Pin;
use atlas_core::stash::StashRecord;
use atlas_core::{RefKind, RefRecord};
use gtk::prelude::*;

use crate::i18n::tr;
use crate::icons;

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder().label(text).xalign(0.0).build();
    for class in classes {
        label.add_css_class(class);
    }
    label
}

/// How far each level of a tree of names is moved in.
pub const INDENT: i32 = 14;

fn row(indent: i32) -> gtk::Box {
    let row = gtk::Box::builder().spacing(6).margin_start(12 + indent).margin_end(12).build();
    row.add_css_class("sidebar-row");
    row
}

// The icon in front of a row. The current branch has it in the accent colour.
fn icon(name: &str, current: bool) -> gtk::Image {
    let image = icons::image(name, 14);
    image.set_width_request(16);
    image.add_css_class("row-icon");
    if current {
        image.add_css_class("current");
    }
    image
}

fn name(text: &str, tip: &str, current: bool) -> gtk::Label {
    let name = label(text, &[]);
    name.set_hexpand(true);
    name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    name.set_tooltip_text(Some(tip));
    if current {
        name.add_css_class("current");
    }
    name
}

/// A branch, remote branch or tag. `shown` is the part of its name that is left once the folders above it and the remote have
/// taken theirs, and `indent` how far in it sits; the tooltip has the whole name.
pub fn ref_row(record: &RefRecord, shown: &str, indent: i32) -> gtk::Box {
    let row = row(indent);
    row.append(&icon(
        match record.kind {
            RefKind::Branch => icons::BRANCH,
            RefKind::Remote => icons::CLOUD,
            RefKind::Tag => icons::TAG,
        },
        record.current,
    ));
    row.append(&name(shown, &record.name, record.current));
    if record.ahead > 0 {
        row.append(&label(&format!("\u{2191}{}", record.ahead), &["success", "sync"]));
    }
    if record.behind > 0 {
        row.append(&label(&format!("\u{2193}{}", record.behind), &["warning", "sync"]));
    }
    if record.merged && !record.current {
        row.append(&label(&tr("merged"), &["merged"]));
    }
    row
}

/// A folder of a tree of names: an arrow that says whether it is open, its name and how many names are in it. The accent marks a folder
/// that holds the branch checked out, so that a closed one still says where it is.
pub fn folder_row(
    folder: &str,
    path: &str,
    indent: i32,
    leaves: usize,
    open: bool,
    holds_current: bool,
) -> (gtk::Box, gtk::Image) {
    let row = row(indent);
    let arrow = gtk::Image::from_icon_name(if open { "pan-down-symbolic" } else { "pan-end-symbolic" });
    arrow.set_width_request(16);
    arrow.add_css_class("row-icon");
    if holds_current {
        arrow.add_css_class("current");
    }
    row.append(&arrow);
    row.append(&name(folder, path, holds_current));
    row.append(&label(&leaves.to_string(), &["dim-label", "caption"]));
    (row, arrow)
}

fn eye_text(visible: bool) -> String {
    if visible { tr("Hide the branch from the graph") } else { tr("Show the branch in the graph") }
}

/// The eye at the end of a branch: it hides the branch from the graph, or shows it again. It is seen when the pointer is on the row,
/// when it has the keyboard, and always while the branch is hidden.
pub fn eye(visible: bool, press: impl Fn() + 'static) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(if visible { "view-reveal-symbolic" } else { "view-conceal-symbolic" })
        .tooltip_text(eye_text(visible))
        .valign(gtk::Align::Center)
        .focus_on_click(false)
        .css_classes(["flat", "circular", "eye"])
        .build();
    if !visible {
        button.add_css_class("off");
    }
    button.update_property(&[gtk::accessible::Property::Label(&eye_text(visible))]);
    button.connect_clicked(move |_| press());
    button
}

/// A commit set aside: its subject, and under it the note, at most two lines.
pub fn pin_row(pin: &Pin) -> gtk::Box {
    let row = row(0);
    row.set_valign(gtk::Align::Start);
    let icon = icon("view-pin-symbolic", false);
    icon.set_valign(gtk::Align::Start);
    icon.set_margin_top(5);
    icon.add_css_class("current");
    row.append(&icon);
    let text = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
    let subject = if pin.subject.is_empty() {
        atlas_core::commit::short_hash(&pin.hash).to_string()
    } else {
        pin.subject.clone()
    };
    let title = name(&subject, "", false);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_margin_top(4);
    text.append(&title);
    if !pin.note.is_empty() {
        let note = label(&pin.note, &["dim-label", "caption"]);
        note.set_wrap(true);
        note.set_lines(2);
        note.set_ellipsize(gtk::pango::EllipsizeMode::End);
        note.set_margin_bottom(4);
        text.append(&note);
    }
    row.set_tooltip_text(Some(&if pin.note.is_empty() { subject } else { format!("{subject}\n{}", pin.note) }));
    row.append(&text);
    row
}

/// The title of a remote above its branches.
pub fn remote_row(remote: &str) -> gtk::Box {
    let row = row(0);
    row.append(&icon(icons::CLOUD, false));
    row.append(&label(remote, &["dim-label"]));
    row
}

/// A stash message without git's "WIP on <branch>: " or "On <branch>: " in front.
pub fn stash_label(message: &str) -> &str {
    let rest = match message.get(..4) {
        Some(head) if head.eq_ignore_ascii_case("wip ") => &message[4..],
        _ => message,
    };
    let Some(after) = rest.get(..3).filter(|head| head.eq_ignore_ascii_case("on ")).map(|_| &rest[3..]) else {
        return message;
    };
    match after.find(':') {
        Some(colon) if colon > 0 && after[colon..].starts_with(": ") => &after[colon + 2..],
        _ => message,
    }
}

pub fn stash_row(stash: &StashRecord) -> gtk::Box {
    let row = row(0);
    row.append(&icon(icons::ARCHIVE, false));
    let text = name(stash_label(&stash.message), &stash.message, false);
    text.set_ellipsize(gtk::pango::EllipsizeMode::End);
    row.append(&text);
    row.append(&label(&stash.reference, &["dim-label", "caption", "monospace"]));
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stash_loses_the_branch_prefix_git_puts_in_front() {
        assert_eq!(stash_label("WIP on main: abc1234 Fix the thing"), "abc1234 Fix the thing");
        assert_eq!(stash_label("On feature/x: half done"), "half done");
        assert_eq!(stash_label("wip ON main: x"), "x");
        assert_eq!(stash_label("custom message"), "custom message");
        assert_eq!(stash_label("On : nothing"), "On : nothing");
        assert_eq!(stash_label("On main:no space"), "On main:no space");
        assert_eq!(stash_label("On"), "On");
        assert_eq!(stash_label(""), "");
        assert_eq!(stash_label("WIP on d\u{e9}j\u{e0}: caf\u{e9}"), "caf\u{e9}");
    }
}

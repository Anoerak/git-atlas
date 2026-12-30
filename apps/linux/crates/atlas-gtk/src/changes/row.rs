//! One row of the Changes list: a group header, a folder or a file.

use atlas_core::diff_model::ChangeGroup;
use atlas_core::status::FileChange;
use gtk::prelude::*;

use super::chip::{line_stats, status_chip};
use super::entries::Entry;
use super::file_menu;
use super::staging::{self, Ask, Callback};
use crate::i18n::{tr, tr_f};

const INDENT: i32 = 14;

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder().label(text).xalign(0.0).build();
    for class in classes {
        label.add_css_class(class);
    }
    label
}

fn row(indent: i32) -> gtk::Box {
    gtk::Box::builder().spacing(8).margin_start(12 + indent).margin_end(12).css_classes(["change-row"]).build()
}

fn arrow(open: bool) -> gtk::Image {
    gtk::Image::from_icon_name(if open { "pan-down-symbolic" } else { "pan-end-symbolic" })
}

// A flat button that shows on the row the pointer is on, and on the selected one.
fn action(icon: &str, tip: &str, on_click: impl Fn() + 'static) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tip)
        .valign(gtk::Align::Center)
        .focusable(false)
        .css_classes(["flat", "circular", "row-action"])
        .build();
    button.connect_clicked(move |_| on_click());
    button
}

fn group_row(group: ChangeGroup, count: usize, open: bool, callback: &Callback) -> gtk::Box {
    let row = row(0);
    row.add_css_class("group-row");
    row.append(&arrow(open));
    row.append(&label(&tr(group.title()), &["group-title"]));
    row.append(&label(&count.to_string(), &["changes-badge"]));
    if staging::has_all(group) {
        row.append(&gtk::Box::builder().hexpand(true).build());
        // Only the files that git already follows have a discard on the header: an untracked file is deleted, so that is asked for one by one.
        if group == ChangeGroup::Changed {
            let discard = gtk::Button::builder()
                .label(tr("Discard all"))
                .valign(gtk::Align::Center)
                .focusable(false)
                .css_classes(["flat", "group-action"])
                .build();
            let callback = callback.clone();
            discard.connect_clicked(move |_| staging::ask(&callback, Ask::DiscardGroup(group)));
            row.append(&discard);
        }
        let button = gtk::Button::builder()
            .label(tr(staging::label(group)))
            .valign(gtk::Align::Center)
            .focusable(false)
            .css_classes(["flat", "group-action"])
            .build();
        let callback = callback.clone();
        button.connect_clicked(move |_| staging::ask(&callback, Ask::Group(group)));
        row.append(&button);
    }
    row
}

pub(crate) fn dir_row(
    name: &str,
    depth: usize,
    folded: bool,
    additions: Option<u32>,
    deletions: Option<u32>,
) -> gtk::Box {
    let row = row(depth as i32 * INDENT);
    row.append(&arrow(!folded));
    let shown = name.trim_end_matches('/');
    let name = label(shown, &[]);
    name.set_hexpand(true);
    name.set_ellipsize(gtk::pango::EllipsizeMode::Start);
    row.append(&name);
    if let Some(stats) = line_stats(additions, deletions) {
        row.append(&stats);
    }
    row
}

/// A file as a row: its letter, its name, where it is when the list is flat, and its line counts.
pub(crate) fn plain_file_row(file: &FileChange, depth: usize, tree: bool) -> gtk::Box {
    let row = row(depth as i32 * INDENT);
    row.append(&status_chip(file.status));
    let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
    let name_label = label(name, &[]);
    name_label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    // A folder that has the file under it already says where it is; a flat list says so beside the name.
    let spacer = gtk::Box::builder().hexpand(true).build();
    row.append(&name_label);
    if !tree && !folder.is_empty() {
        let folder_label = label(folder, &["dim-label", "folder-name"]);
        folder_label.set_ellipsize(gtk::pango::EllipsizeMode::Start);
        folder_label.set_hexpand(true);
        row.append(&folder_label);
    } else {
        row.append(&spacer);
    }
    if let Some(old) = &file.old_path {
        row.set_tooltip_text(Some(&tr_f!("{path} from {old}", path = file.path, old = old)));
    } else {
        row.set_tooltip_text(Some(&file.path));
    }
    if let Some(stats) = line_stats(file.additions, file.deletions) {
        row.append(&stats);
    }
    row
}

fn file_row(group: ChangeGroup, file: &FileChange, depth: usize, tree: bool, callback: &Callback) -> gtk::Box {
    let row = plain_file_row(file, depth, tree);
    let (icon, tip) = if group == ChangeGroup::Staged {
        ("list-remove-symbolic", tr("Unstage"))
    } else {
        ("list-add-symbolic", tr("Stage"))
    };
    let (callback, file) = (callback.clone(), file.clone());
    if staging::can_discard(group) {
        row.append(&action("edit-undo-symbolic", &tr("Discard changes"), {
            let (callback, file) = (callback.clone(), file.clone());
            move || staging::ask(&callback, Ask::DiscardFile(group, file.clone()))
        }));
    }
    row.append(&action(icon, &tip, {
        let (callback, file) = (callback.clone(), file.clone());
        move || staging::ask(&callback, Ask::File(group, file.clone()))
    }));
    // A right click on the file opens its menu where the pointer is.
    let weak = row.downgrade();
    crate::menu::on_right_click(&row, move |x, y| {
        if let Some(row) = weak.upgrade() {
            file_menu::open(&row, group, &file, &callback, Some((x, y)));
        }
    });
    row
}

/// The name a folder row of the Changes list carries, so that the menu key can tell which folder has the keyboard.
pub(super) const FOLDER_PREFIX: &str = "folder\t";

/// A folder with the buttons that act on all of its files, shown on the row that has the pointer, and its menu.
fn folder_row(group: ChangeGroup, path: &str, dir: &DirLine, callback: &Callback) -> gtk::Box {
    let row = dir_row(dir.name, dir.depth, dir.folded, dir.additions, dir.deletions);
    row.set_widget_name(&format!("{FOLDER_PREFIX}{}\t{path}", group.title()));
    row.set_tooltip_text(Some(path));
    if staging::can_discard(group) {
        let (callback, path) = (callback.clone(), path.to_string());
        row.append(&action("edit-undo-symbolic", &tr("Discard changes in this folder"), move || {
            staging::ask(&callback, Ask::DiscardFolder(group, path.clone()))
        }));
    }
    if staging::has_all(group) {
        let (callback, path) = (callback.clone(), path.to_string());
        let (icon, tip) = if group == ChangeGroup::Staged {
            ("list-remove-symbolic", tr("Unstage this folder"))
        } else {
            ("list-add-symbolic", tr("Stage this folder"))
        };
        row.append(&action(icon, &tip, move || staging::ask(&callback, Ask::Folder(group, path.clone()))));
    }
    let (weak, callback, path, folded) = (row.downgrade(), callback.clone(), path.to_string(), dir.folded);
    crate::menu::on_right_click(&row, move |x, y| {
        if let Some(row) = weak.upgrade() {
            file_menu::open_folder(&row, group, &path, folded, &callback, Some((x, y)));
        }
    });
    row
}

struct DirLine<'a> {
    name: &'a str,
    depth: usize,
    folded: bool,
    additions: Option<u32>,
    deletions: Option<u32>,
}

pub fn build(entry: &Entry, callback: &Callback) -> gtk::Box {
    match entry {
        Entry::Group { group, count, open } => group_row(*group, *count, *open, callback),
        Entry::Dir { group, path, name, depth, folded, additions, deletions } => folder_row(
            *group,
            path,
            &DirLine { name, depth: *depth, folded: *folded, additions: *additions, deletions: *deletions },
            callback,
        ),
        Entry::File { group, file, depth, tree } => file_row(*group, file, *depth, *tree, callback),
    }
}

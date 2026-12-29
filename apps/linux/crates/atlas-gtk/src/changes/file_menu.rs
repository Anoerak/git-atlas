//! The menu of a file of the Changes list: the entries the macOS app offers on a file that has not been committed.

use atlas_core::diff_model::ChangeGroup;
use atlas_core::status::FileChange;
use gtk::glib;
use gtk::prelude::*;

use super::staging::{self, Ask, Callback};
use crate::i18n::tr;
use crate::menu::{self, Item, Sections};

fn sections(group: ChangeGroup, file: &FileChange, asks: &Callback, parent: &gtk::Widget) -> Sections {
    let mut items = Vec::new();
    // A file in conflict is staged once it is resolved, from its own row.
    if group != ChangeGroup::Conflicted {
        let (asks, file) = (asks.clone(), file.clone());
        let label = if group == ChangeGroup::Staged { tr("Unstage") } else { tr("Stage") };
        items.push(Item::new(label, move || staging::ask(&asks, Ask::File(group, file.clone()))).into());
    }
    let (parent, path): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), file.path.clone());
    items.push(
        Item::new(tr("Copy Path"), move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &path);
            }
        })
        .into(),
    );
    let mut sections = vec![items];
    // What cannot be taken back is apart from the rest and asks before it runs.
    if staging::can_discard(group) {
        let (asks, file) = (asks.clone(), file.clone());
        sections.push(vec![
            Item::new(tr("Discard Changes…"), move || staging::ask(&asks, Ask::DiscardFile(group, file.clone())))
                .into(),
        ]);
    }
    sections
}

fn folder_sections(group: ChangeGroup, path: &str, folded: bool, asks: &Callback) -> Sections {
    let ask = |what: Ask| {
        let asks = asks.clone();
        move || staging::ask(&asks, what.clone())
    };
    let mut first = Vec::new();
    if staging::has_all(group) {
        let label = if group == ChangeGroup::Staged { tr("Unstage Folder") } else { tr("Stage Folder") };
        first.push(Item::new(label, ask(Ask::Folder(group, path.to_string()))).into());
    }
    first.push(
        Item::new(
            if folded { tr("Expand Folder") } else { tr("Collapse Folder") },
            ask(Ask::Fold(group, path.to_string())),
        )
        .into(),
    );
    let folds = vec![
        Item::new(tr("Collapse All Folders"), ask(Ask::FoldAll(true))).into(),
        Item::new(tr("Expand All Folders"), ask(Ask::FoldAll(false))).into(),
    ];
    let mut sections = vec![first, folds];
    if staging::can_discard(group) {
        sections.push(vec![Item::new(tr("Discard Changes…"), ask(Ask::DiscardFolder(group, path.to_string()))).into()]);
    }
    sections
}

/// Opens the menu of the folder `path` of a group: at `at` for a click, or along the row for the menu key.
pub fn open_folder(
    parent: &impl IsA<gtk::Widget>,
    group: ChangeGroup,
    path: &str,
    folded: bool,
    asks: &Callback,
    at: Option<(f64, f64)>,
) {
    menu::show(parent, folder_sections(group, path, folded, asks), at);
}

/// Opens the menu of `file` on `parent`: at `at` for a click, or along the row for the menu key.
pub fn open(
    parent: &impl IsA<gtk::Widget>,
    group: ChangeGroup,
    file: &FileChange,
    asks: &Callback,
    at: Option<(f64, f64)>,
) {
    menu::show(parent, sections(group, file, asks, parent.upcast_ref()), at);
}

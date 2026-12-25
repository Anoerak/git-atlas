//! The menu of a file of the Changes list: the entries the macOS app offers on a file that has not been committed.

use atlas_core::diff_model::ChangeGroup;
use atlas_core::status::FileChange;
use gtk::glib;
use gtk::prelude::*;

use super::staging::{self, Ask, Callback};
use crate::menu::{self, Item, Sections};

fn sections(group: ChangeGroup, file: &FileChange, asks: &Callback, parent: &gtk::Widget) -> Sections {
    let mut items = Vec::new();
    // A file in conflict is staged once it is resolved, from its own row.
    if group != ChangeGroup::Conflicted {
        let (asks, file) = (asks.clone(), file.clone());
        let label = if group == ChangeGroup::Staged { "Unstage" } else { "Stage" };
        items.push(Item::new(label, move || staging::ask(&asks, Ask::File(group, file.clone()))).into());
    }
    let (parent, path): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), file.path.clone());
    items.push(
        Item::new("Copy Path", move || {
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
        sections.push(vec![Item::new("Discard Changes…", move || staging::ask(&asks, Ask::DiscardFile(group, file.clone()))).into()]);
    }
    sections
}

/// Opens the menu of `file` on `parent`: at `at` for a click, or along the row for the menu key.
pub fn open(parent: &impl IsA<gtk::Widget>, group: ChangeGroup, file: &FileChange, asks: &Callback, at: Option<(f64, f64)>) {
    menu::show(parent, sections(group, file, asks, parent.upcast_ref()), at);
}

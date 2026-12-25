//! The menu of a pinned commit in the sidebar: change its note, take the pin off, copy its hash.

use std::rc::Rc;

use atlas_core::pins::Pin;
use gtk::glib;
use gtk::prelude::*;

use crate::menu::{self, Item, Sections};
use crate::pick::Pick;

pub fn sections(pin: &Pin, parent: &gtk::Widget, send: Rc<dyn Fn(Pick)>) -> Sections {
    let item = |label: &str, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let copy = {
        let (parent, text): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), pin.hash.clone());
        Item::new("Copy Commit Hash", move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &text);
            }
        })
    };
    vec![
        vec![item("Edit Note…", Pick::EditPinNote { hash: pin.hash.clone() }).into(), item("Unpin Commit", Pick::UnpinCommit { hash: pin.hash.clone() }).into()],
        vec![copy.into()],
    ]
}

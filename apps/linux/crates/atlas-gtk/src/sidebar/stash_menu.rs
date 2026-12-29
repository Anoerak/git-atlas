//! The menu of a stash of the sidebar: put its changes back, with or without dropping it, or drop it.

use std::rc::Rc;

use atlas_core::stash::StashRecord;
use gtk::glib;
use gtk::prelude::*;

use crate::i18n::tr;
use crate::menu::{self, Item, Sections};
use crate::pick::Pick;

pub fn sections(stash: &StashRecord, parent: &gtk::Widget, send: Rc<dyn Fn(Pick)>) -> Sections {
    let item = |label: &str, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let hash = stash.hash.clone();
    let copy = {
        let (parent, text): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), stash.reference.clone());
        Item::new(tr("Copy Name"), move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &text);
            }
        })
    };
    vec![
        vec![
            item(&tr("Apply Stash"), Pick::ApplyStash { hash: hash.clone() }).into(),
            item(&tr("Pop Stash"), Pick::PopStash { hash: hash.clone() }).into(),
        ],
        vec![item(&tr("Drop Stash…"), Pick::DropStash { hash, reference: stash.reference.clone() }).into()],
        vec![copy.into()],
    ]
}

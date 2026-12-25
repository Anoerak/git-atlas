//! The menu of a branch, a remote branch or a tag of the sidebar. A stash has its own, in stash_menu.

use std::rc::Rc;

use atlas_core::ref_actions::CheckoutKind;
use atlas_core::{RefKind, RefRecord};
use gtk::glib;
use gtk::prelude::*;

use crate::menu::{self, Item, Sections};
use crate::pick::Pick;

/// `head` is the branch that is checked out, which a merge goes into. `focus` keeps the graph on the ref; a tag has none.
pub fn sections(record: &RefRecord, head: Option<&str>, parent: &gtk::Widget, send: Rc<dyn Fn(Pick)>, focus: Option<Rc<dyn Fn()>>) -> Sections {
    let name = record.name.clone();
    let item = |label: String, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let into = head.unwrap_or("the branch").to_string();
    let merge = || {
        let enabled = head.is_some() && !record.current;
        item(format!("Merge into {into}…"), Pick::Merge { target: name.clone(), name: name.clone() }).when(enabled)
    };
    let copy = {
        let (parent, text): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), name.clone());
        Item::new("Copy Name", move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &text);
            }
        })
    };
    let compare = {
        let enabled = head.is_some() && !record.current;
        item(format!("Compare with {into}"), Pick::CompareRefs { base: head.unwrap_or_default().to_string(), target: name.clone() }).when(enabled)
    };
    let mut sections: Sections = Vec::new();
    match record.kind {
        RefKind::Branch => {
            sections.push(vec![item("Checkout".into(), Pick::Checkout { target: name.clone(), kind: CheckoutKind::Branch }).when(!record.current).into(), merge().into()]);
            sections.push(vec![
                item("Rename…".into(), Pick::RenameBranch { name: name.clone() }).into(),
                item("Delete Branch…".into(), Pick::DeleteBranch { name: name.clone() }).when(!record.current).into(),
            ]);
        }
        RefKind::Remote => {
            sections.push(vec![item("Checkout as Local Branch".into(), Pick::Checkout { target: name.clone(), kind: CheckoutKind::Remote }).into(), merge().into()]);
            if let Some(remote) = &record.remote {
                sections.push(vec![item("Delete Remote Branch…".into(), Pick::DeleteRemoteBranch { remote: remote.clone(), name: name.clone() }).into()]);
            }
        }
        RefKind::Tag => {
            sections.push(vec![
                item("Checkout (Detached)".into(), Pick::Checkout { target: name.clone(), kind: CheckoutKind::Tag }).into(),
                item("Push Tag".into(), Pick::PushTag { name: name.clone() }).into(),
            ]);
            sections.push(vec![item("Delete Tag…".into(), Pick::DeleteTag { name: name.clone() }).into()]);
        }
    }
    // A tag has no branch to compare with and no focus.
    let mut view = Vec::new();
    if record.kind != RefKind::Tag {
        view.push(compare.into());
    }
    if let Some(focus) = focus {
        view.push(Item::new("Focus the graph on this branch", move || focus()).into());
    }
    if !view.is_empty() {
        sections.push(view);
    }
    sections.push(vec![copy.into()]);
    sections
}

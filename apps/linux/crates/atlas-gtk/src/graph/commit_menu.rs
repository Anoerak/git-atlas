//! The menu of a commit of the graph: the same entries as the macOS app's, for what the Linux core can do.

use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::ref_actions::{CheckoutKind, ResetMode};
use gtk::glib;
use gtk::prelude::*;

use crate::menu::{self, Entry, Item, Sections};
use crate::pick::Pick;

pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub pinned: bool,
    pub is_merge: bool,
}

/// `head` is the branch that is checked out: a merge and a reset need one, and the entries name it.
/// `selected` is the commit that was chosen for Compare, if one was.
pub fn sections(commit: &Commit, head: Option<&str>, selected: Option<&str>, parent: &gtk::Widget, send: Rc<dyn Fn(Pick)>) -> Sections {
    let has_head = head.is_some();
    let into = head.unwrap_or("the branch").to_string();
    let item = |label: String, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let reset = |label: &str, mode| item(label.to_string(), Pick::Reset { hash: commit.hash.clone(), subject: commit.subject.clone(), mode }).when(has_head);
    let copy = |label: &str, text: String| {
        let parent: glib::WeakRef<gtk::Widget> = parent.downgrade();
        Item::new(label, move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &text);
            }
        })
    };
    let hash = commit.hash.clone();
    let pin = if commit.pinned {
        item("Unpin Commit".into(), Pick::UnpinCommit { hash: hash.clone() })
    } else {
        item("Pin Commit…".into(), Pick::PinCommit { hash: hash.clone(), subject: commit.subject.clone() })
    };
    let mut compare = vec![pin.into(), item("Select for Compare".into(), Pick::SelectForCompare { hash: hash.clone() }).into()];
    if let Some(selected) = selected.filter(|selected| *selected != hash) {
        compare.push(item(format!("Compare with {}", short_hash(selected)), Pick::CompareWithSelected { selected: selected.to_string(), hash: hash.clone() }).into());
    }
    vec![
        vec![
            item("Checkout Commit (Detached)".into(), Pick::Checkout { target: hash.clone(), kind: CheckoutKind::Commit }).into(),
            item("Create Branch Here…".into(), Pick::CreateBranch { at: hash.clone() }).into(),
            item("Create Tag Here…".into(), Pick::CreateTag { at: hash.clone() }).into(),
        ],
        compare,
        vec![
            item(format!("Merge into {into}…"), Pick::Merge { target: hash.clone(), name: short_hash(&hash).to_string() }).when(has_head).into(),
            item("Cherry-pick…".into(), Pick::CherryPick { hash: hash.clone(), subject: commit.subject.clone(), is_merge: commit.is_merge }).into(),
            item("Revert…".into(), Pick::Revert { hash: hash.clone(), subject: commit.subject.clone(), is_merge: commit.is_merge }).into(),
            Entry::Sub(
                format!("Reset {into} to Here"),
                vec![reset("Soft: Keep All Changes", ResetMode::Soft), reset("Mixed: Keep Changes, Unstaged", ResetMode::Mixed), reset("Hard: Discard All Changes", ResetMode::Hard)],
            ),
        ],
        vec![
            copy("Copy Commit Hash", hash.clone()).into(),
            copy("Copy Subject", commit.subject.clone()).into(),
            item("Open on Remote".into(), Pick::OpenOnRemote { hash }).into(),
        ],
    ]
}

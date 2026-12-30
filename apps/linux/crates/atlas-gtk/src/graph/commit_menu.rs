//! The menu of a commit of the graph: the same entries as the macOS app's, for what the Linux core can do.

use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::ref_actions::{CheckoutKind, ResetMode};
use gtk::glib;
use gtk::prelude::*;

use crate::i18n::{tr, tr_f};
use crate::menu::{self, Entry, Item, Sections};
use crate::pick::Pick;

/// A local branch and the commit it points at.
#[derive(Clone)]
pub struct LocalBranch {
    pub name: String,
    pub tip: String,
}

/// The longest list of branches a submenu shows; a repository with more has the rest in the sidebar.
const SUBMENU_LIMIT: usize = 40;

pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub pinned: bool,
    pub is_merge: bool,
    /// What the branch that is checked out points at: it cannot be rebased onto itself.
    pub head_hash: Option<String>,
    pub branches: Vec<LocalBranch>,
}

/// `head` is the branch that is checked out: a merge and a reset need one, and the entries name it.
/// `selected` is the commit that was chosen for Compare, if one was.
pub fn sections(
    commit: &Commit,
    head: Option<&str>,
    selected: Option<&str>,
    parent: &gtk::Widget,
    send: Rc<dyn Fn(Pick)>,
) -> Sections {
    let has_head = head.is_some();
    let into = head.map(str::to_string).unwrap_or_else(|| tr("the branch"));
    let item = |label: String, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let reset = |label: &str, mode| {
        item(label.to_string(), Pick::Reset { hash: commit.hash.clone(), subject: commit.subject.clone(), mode })
            .when(has_head)
    };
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
        item(tr("Unpin Commit"), Pick::UnpinCommit { hash: hash.clone() })
    } else {
        item(tr("Pin Commit…"), Pick::PinCommit { hash: hash.clone(), subject: commit.subject.clone() })
    };
    let is_head = commit.head_hash.as_deref() == Some(hash.as_str());
    let pick_onto: Vec<Item> = commit
        .branches
        .iter()
        .take(SUBMENU_LIMIT)
        .map(|branch| item(branch.name.clone(), Pick::PickOnto { hash: hash.clone(), target: branch.name.clone() }))
        .collect();
    let move_here: Vec<Item> = commit
        .branches
        .iter()
        .filter(|branch| branch.tip != hash)
        .take(SUBMENU_LIMIT)
        .map(|branch| {
            item(branch.name.clone(), Pick::MoveBranchHere { branch: branch.name.clone(), hash: hash.clone() })
        })
        .collect();
    let mut compare =
        vec![pin.into(), item(tr("Select for Compare"), Pick::SelectForCompare { hash: hash.clone() }).into()];
    if let Some(selected) = selected.filter(|selected| *selected != hash) {
        compare.push(
            item(
                tr_f!("Compare with {commit}", commit = short_hash(selected)),
                Pick::CompareWithSelected { selected: selected.to_string(), hash: hash.clone() },
            )
            .into(),
        );
    }
    vec![
        vec![
            item(tr("Checkout Commit (Detached)"), Pick::Checkout { target: hash.clone(), kind: CheckoutKind::Commit })
                .into(),
            item(tr("Create Branch Here…"), Pick::CreateBranch { at: hash.clone() }).into(),
            item(tr("Create Tag Here…"), Pick::CreateTag { at: hash.clone() }).into(),
        ],
        compare,
        vec![
            item(
                tr_f!("Merge into {into}…", into = into),
                Pick::Merge { target: hash.clone(), name: short_hash(&hash).to_string() },
            )
            .when(has_head)
            .into(),
            item(
                tr_f!("Rebase {into} onto This…", into = into),
                Pick::Rebase { onto: hash.clone(), name: short_hash(&hash).to_string() },
            )
            .when(has_head && !is_head)
            .into(),
            item(
                tr_f!("Interactive Rebase {into} onto This…", into = into),
                Pick::RebaseInteractive { onto: hash.clone() },
            )
            .when(has_head && !is_head)
            .into(),
            item(
                tr("Cherry-pick…"),
                Pick::CherryPick { hash: hash.clone(), subject: commit.subject.clone(), is_merge: commit.is_merge },
            )
            .when(!is_head)
            .into(),
            Entry::Sub(tr("Cherry-pick onto Branch"), pick_onto),
            Entry::Sub(tr("Move Branch Here"), move_here),
            item(
                tr("Revert…"),
                Pick::Revert { hash: hash.clone(), subject: commit.subject.clone(), is_merge: commit.is_merge },
            )
            .into(),
            Entry::Sub(
                tr_f!("Reset {into} to Here", into = into),
                vec![
                    reset(&tr("Soft: Keep All Changes"), ResetMode::Soft),
                    reset(&tr("Mixed: Keep Changes, Unstaged"), ResetMode::Mixed),
                    reset(&tr("Hard: Discard All Changes"), ResetMode::Hard),
                ],
            ),
        ],
        vec![item(tr("Where Did This Go?…"), Pick::WhereWent { hash: hash.clone() }).into()],
        vec![
            copy(&tr("Copy Commit Hash"), hash.clone()).into(),
            copy(&tr("Copy Subject"), commit.subject.clone()).into(),
            item(tr("Open on Remote"), Pick::OpenOnRemote { hash }).into(),
        ],
    ]
}

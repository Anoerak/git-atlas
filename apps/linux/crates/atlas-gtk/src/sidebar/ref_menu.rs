//! The menu of a branch, a remote branch or a tag of the sidebar. A stash has its own, in stash_menu.

use std::rc::Rc;

use atlas_core::ref_actions::CheckoutKind;
use atlas_core::{RefKind, RefRecord};
use gtk::glib;
use gtk::prelude::*;

use crate::i18n::{tr, tr_f};
use crate::menu::{self, Item, Sections};
use crate::pick::Pick;

/// `head` is the branch that is checked out, which a merge goes into. `focus` keeps the graph on the ref; a tag has none.
pub fn sections(
    record: &RefRecord,
    head: Option<&str>,
    parent: &gtk::Widget,
    send: Rc<dyn Fn(Pick)>,
    focus: Option<Rc<dyn Fn()>>,
) -> Sections {
    let name = record.name.clone();
    let item = |label: String, pick: Pick| {
        let send = send.clone();
        Item::new(label, move || send(pick.clone()))
    };
    let into = head.map(str::to_string).unwrap_or_else(|| tr("the branch"));
    let merge = || {
        let enabled = head.is_some() && !record.current;
        item(tr_f!("Merge into {into}…", into = into), Pick::Merge { target: name.clone(), name: name.clone() })
            .when(enabled)
    };
    let copy = {
        let (parent, text): (glib::WeakRef<gtk::Widget>, String) = (parent.downgrade(), name.clone());
        Item::new(tr("Copy Name"), move || {
            if let Some(parent) = parent.upgrade() {
                menu::copy(&parent, &text);
            }
        })
    };
    let compare = {
        let enabled = head.is_some() && !record.current;
        item(
            tr_f!("Compare with {into}", into = into),
            Pick::CompareRefs { base: head.unwrap_or_default().to_string(), target: name.clone() },
        )
        .when(enabled)
    };
    let rebase = || {
        let enabled = head.is_some() && !record.current;
        item(tr_f!("Rebase {into} onto This…", into = into), Pick::Rebase { onto: name.clone(), name: name.clone() })
            .when(enabled)
    };
    let rebase_interactive = || {
        let enabled = head.is_some() && !record.current;
        item(tr_f!("Interactive Rebase {into} onto This…", into = into), Pick::RebaseInteractive { onto: name.clone() })
            .when(enabled)
    };
    let notes = item(tr("Release Notes since Here…"), Pick::ReleaseNotes { from: name.clone() });
    let mut sections: Sections = Vec::new();
    match record.kind {
        RefKind::Branch => {
            sections.push(vec![
                item(tr("Checkout"), Pick::Checkout { target: name.clone(), kind: CheckoutKind::Branch })
                    .when(!record.current)
                    .into(),
                merge().into(),
                rebase().into(),
                rebase_interactive().into(),
            ]);
            sections.push(vec![item(tr("Open a Pull Request…"), Pick::OpenPullRequest { name: name.clone() }).into()]);
            sections.push(vec![
                item(tr("Rename…"), Pick::RenameBranch { name: name.clone() }).into(),
                item(tr("Delete Branch…"), Pick::DeleteBranch { name: name.clone() }).when(!record.current).into(),
            ]);
        }
        RefKind::Remote => {
            sections.push(vec![
                item(
                    tr("Checkout as Local Branch"),
                    Pick::Checkout { target: name.clone(), kind: CheckoutKind::Remote },
                )
                .into(),
                merge().into(),
                rebase().into(),
                rebase_interactive().into(),
            ]);
            if let Some(remote) = &record.remote {
                sections.push(vec![
                    item(
                        tr("Delete Remote Branch…"),
                        Pick::DeleteRemoteBranch { remote: remote.clone(), name: name.clone() },
                    )
                    .into(),
                ]);
            }
        }
        RefKind::Tag => {
            sections.push(vec![
                item(tr("Checkout (Detached)"), Pick::Checkout { target: name.clone(), kind: CheckoutKind::Tag })
                    .into(),
                item(tr("Push Tag"), Pick::PushTag { name: name.clone() }).into(),
            ]);
            sections.push(vec![item(tr("Delete Tag…"), Pick::DeleteTag { name: name.clone() }).into()]);
        }
    }
    // A tag has no branch to compare with and no focus.
    let mut view = Vec::new();
    if record.kind != RefKind::Tag {
        view.push(compare.into());
    }
    view.push(notes.into());
    if let Some(focus) = focus {
        view.push(Item::new(tr("Focus the graph on this branch"), move || focus()).into());
    }
    if !view.is_empty() {
        sections.push(view);
    }
    sections.push(vec![copy.into()]);
    sections
}

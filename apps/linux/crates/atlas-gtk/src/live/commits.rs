//! The locked commit: which one it is across reads, the column that shows it, and the diff of one of its files.

use std::rc::Rc;

use atlas_core::commit_detail::read_commit;
use atlas_core::diff_model::DiffTarget;
use atlas_core::read_diff::read_diff;
use atlas_core::{Failure, Git, GraphData};
use gtk::{gio, glib};

use super::Live;
use crate::i18n::tr;

/// Keeps the lock across a read: on the head commit until another is picked, and on the head again when the one picked has left the
/// graph. The commit locked is shown in the column unless it already is.
pub(super) fn sync_selection(live: &Rc<Live>, graph: &GraphData) {
    let picked = live.locked.borrow().clone();
    let hash = picked.filter(|hash| graph.rows.iter().any(|row| &row.hash == hash)).or_else(|| graph.head_hash.clone());
    live.locked.replace(hash.clone());
    let Some(hash) = hash else {
        // A repository with no commit yet.
        live.commit_shown.replace(None);
        live.commit_asked.set(live.commit_asked.get() + 1);
        live.view.graph.clear_commit();
        return;
    };
    live.view.table.set_locked(&hash);
    show(live, &hash);
}

/// The user locked a commit.
pub(super) fn picked(live: &Rc<Live>, hash: &str) {
    live.locked.replace(Some(hash.to_string()));
    show(live, hash);
}

fn show(live: &Rc<Live>, hash: &str) {
    if live.commit_shown.borrow().as_deref() == Some(hash) {
        return;
    }
    request_commit(live, hash.to_string());
}

fn request_commit(live: &Rc<Live>, hash: String) {
    let asked = live.commit_asked.get() + 1;
    live.commit_asked.set(asked);
    live.commit_shown.replace(Some(hash.clone()));
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || read_commit(&Git::new(root).with_cancel(cancel), &hash)).await;
        if live.commit_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        match read {
            Ok(Ok(view)) => live.view.graph.show_commit(view),
            Ok(Err(error)) if error.failure == Failure::Cancelled => {}
            // Forgotten, so that the next read of the repository tries again.
            Ok(Err(error)) => {
                live.commit_shown.replace(None);
                live.view.graph.fail_commit(&error.message());
            }
            Err(_) => {
                live.commit_shown.replace(None);
                live.view.graph.fail_commit(&tr("The read stopped unexpectedly."));
            }
        }
    });
}

/// Reads the diff of a file of a commit off the UI thread and hands it to the graph page, unless a later request has been made since.
pub(super) fn request_diff(live: &Rc<Live>, target: DiffTarget) {
    let asked = live.commit_diff_asked.get() + 1;
    live.commit_diff_asked.set(asked);
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel, wanted) = (live.root.clone(), live.cancel.clone(), target.clone());
        let read = gio::spawn_blocking(move || read_diff(&Git::new(root).with_cancel(cancel), &wanted)).await;
        if live.commit_diff_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        let result = match read {
            Ok(Ok(diff)) => Ok(diff),
            Ok(Err(error)) if error.failure == Failure::Cancelled => return,
            Ok(Err(error)) => Err(error.message()),
            Err(_) => Err(tr("The read stopped unexpectedly.")),
        };
        live.view.graph.diff_ready(&target, result);
    });
}

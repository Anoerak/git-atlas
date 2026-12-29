//! Compare: the two refs of the page read off the UI thread, and the diff of one of its files.

use std::rc::Rc;

use atlas_core::compare_model::{CompareData, MergePreview};
use atlas_core::diff_model::DiffTarget;
use atlas_core::read_compare::{read_compare, read_merge_preview};
use atlas_core::read_diff::read_diff;
use atlas_core::{Failure, Git, GitError};
use gtk::{gio, glib};

use super::Live;
use crate::compare::Choice;
use crate::i18n::tr;

type Read = (Result<CompareData, GitError>, Option<MergePreview>);

/// Reads the two refs of `choice` and shows what is found, unless the choice changed meanwhile.
pub(super) fn ask(live: &Rc<Live>, choice: Choice) {
    let (Some(base), Some(target)) = (choice.base.clone(), choice.target.clone()) else {
        live.compare_asked.set(live.compare_asked.get() + 1);
        live.view.compare.set_busy(false);
        return live.view.compare.prompt();
    };
    let asked = live.compare_asked.get() + 1;
    live.compare_asked.set(asked);
    live.view.compare.set_busy(true);
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || -> Read {
            let git = Git::new(root).with_cancel(cancel);
            // The merge is looked at while the lists are read: they do not depend on each other.
            std::thread::scope(|scope| {
                let preview = scope.spawn(|| read_merge_preview(&git, &base, &target).ok());
                let data = read_compare(&git, &base, &target, choice.mode);
                (data, preview.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            })
        })
        .await;
        if live.compare_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        live.view.compare.set_busy(false);
        match read {
            Ok((Ok(data), preview)) => live.view.compare.show(data, preview),
            Ok((Err(error), _)) if error.failure == Failure::Cancelled => {}
            Ok((Err(error), _)) => live.view.compare.fail(&error.message()),
            Err(_) => live.view.compare.fail(&tr("The read stopped unexpectedly.")),
        }
    });
}

/// Reads the page's own choice again: the refs moved, or the page was entered.
pub(super) fn refresh(live: &Rc<Live>) {
    let choice = live.view.compare.choice();
    if choice.base.is_some() && choice.target.is_some() {
        ask(live, choice);
    }
}

/// Reads the diff of a file of the comparison off the UI thread and hands it to the page, unless a later request has been made since.
pub(super) fn request_diff(live: &Rc<Live>, target: DiffTarget) {
    let asked = live.compare_diff_asked.get() + 1;
    live.compare_diff_asked.set(asked);
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel, wanted) = (live.root.clone(), live.cancel.clone(), target.clone());
        let read = gio::spawn_blocking(move || read_diff(&Git::new(root).with_cancel(cancel), &wanted)).await;
        if live.compare_diff_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        let result = match read {
            Ok(Ok(diff)) => Ok(diff),
            Ok(Err(error)) if error.failure == Failure::Cancelled => return,
            Ok(Err(error)) => Err(error.message()),
            Err(_) => Err(tr("The read stopped unexpectedly.")),
        };
        live.view.compare.diff_ready(&target, result);
    });
}

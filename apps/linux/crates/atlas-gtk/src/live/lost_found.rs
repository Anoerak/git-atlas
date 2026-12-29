//! Lost and found: the commits no branch reaches, read from the reflogs when the dialog opens and from every object on request. What the
//! dialog asks for runs here, off the UI thread, in the repository of the window.

use std::rc::Rc;

use atlas_core::cancel::CancelToken;
use atlas_core::lost_found::{Detail, LostTip, detail, find, find_deep, keep};
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::lost_found_dialog::{self, Backend};
use super::{Live, reload};
use crate::i18n::tr;

pub(super) fn open(live: &Rc<Live>) {
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let read = gio::spawn_blocking(move || find(&Git::new(root).with_cancel(cancel))).await;
        if live.cancel.is_cancelled() {
            return;
        }
        match flatten(read) {
            Ok(tips) => lost_found_dialog::show(&live.ui, &tips, Rc::new(Source { live: live.clone() })),
            Err(text) => live.ui.toast(&text),
        }
    });
}

fn flatten<T>(done: Result<Result<T, ActionError>, Box<dyn std::any::Any + Send>>) -> Result<T, String> {
    match done {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(error.message()),
        Err(_) => Err(tr("The action stopped unexpectedly.").to_string()),
    }
}

struct Source {
    live: Rc<Live>,
}

impl Backend for Source {
    fn deep(&self, cancel: CancelToken, done: Box<dyn FnOnce(Result<Vec<LostTip>, String>)>) {
        let root = self.live.root.clone();
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || find_deep(&Git::new(root).with_cancel(cancel))).await;
            done(flatten(read));
        });
    }

    fn detail(&self, hash: String, done: Box<dyn FnOnce(Result<Detail, String>)>) {
        let (root, cancel) = (self.live.root.clone(), self.live.cancel.clone());
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || detail(&Git::new(root).with_cancel(cancel), &hash)).await;
            done(flatten(read));
        });
    }

    fn keep(&self, hash: String, subject: String, done: Box<dyn FnOnce(Result<String, String>)>) {
        let live = self.live.clone();
        glib::spawn_future_local(async move {
            let (root, cancel) = (live.root.clone(), live.cancel.clone());
            let kept = gio::spawn_blocking(move || keep(&Git::new(root).with_cancel(cancel), &hash, &subject)).await;
            let result = flatten(kept);
            if result.is_ok() {
                reload(&live);
            }
            done(result);
        });
    }
}

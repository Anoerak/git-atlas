//! Search: a query run over the whole history off the UI thread.

use std::rc::Rc;

use atlas_core::Git;
use atlas_core::read_search::read_search;
use atlas_core::search_model::SearchQuery;
use gtk::{gio, glib};

use super::Live;
use crate::i18n::tr;

pub(super) fn ask(live: &Rc<Live>, query: SearchQuery) {
    let asked = live.search_asked.get() + 1;
    live.search_asked.set(asked);
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel, wanted) = (live.root.clone(), live.cancel.clone(), query.clone());
        let read = gio::spawn_blocking(move || read_search(&Git::new(root).with_cancel(cancel), &wanted)).await;
        if live.search_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        let result = read.unwrap_or_else(|_| atlas_core::search_model::SearchResult {
            error: Some(tr("The search stopped unexpectedly.")),
            ..Default::default()
        });
        live.view.search.show(query, result);
    });
}

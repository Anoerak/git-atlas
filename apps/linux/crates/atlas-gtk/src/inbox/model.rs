//! The notifications of the signed-in account, one copy for the whole process: read on a worker with the ETag of the last read, and
//! changed at once when a thread is opened, done or muted, then put back if GitHub refuses. The windows only listen. The reading
//! starts at sign-in and stops at sign-out.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::CancelToken;
use atlas_github::GitHubError;
use atlas_github::attention::{Attention, summarize_attention, unread_threads};
use atlas_github::fetch_notifications::{Poll, mark_done, mark_read, mute_thread, poll_notifications};
use atlas_github::fetch_pull_requests::map_concurrently;
use atlas_github::inbox_scope::InboxScope;
use atlas_github::notification::{Notification, newest_first};
use atlas_github::notification_view::{InboxSummary, summarize_inbox};
use atlas_github::sections::SectionMap;
use gtk::{gio, glib};

use crate::github::{self, Source, State};
use crate::i18n::{tr, tr_nf};
use crate::poll::{TICK_SECONDS, due, now_secs};
use crate::settings;

// Threads done or muted at once, as in the macOS app.
const WRITES_AT_ONCE: usize = 4;

type Listener = Rc<dyn Fn()>;

struct Inner {
    items: RefCell<Rc<Vec<Notification>>>,
    etag: RefCell<Option<String>>,
    // The seconds GitHub last asked to wait: the floor of the interval.
    wait: Cell<f64>,
    loaded: Cell<bool>,
    refreshed: Cell<Option<i64>>,
    error: RefCell<Option<String>>,
    loading: Cell<bool>,
    signed_in: Cell<bool>,
    last_try: Cell<Option<i64>>,
    cancel: RefCell<Option<CancelToken>>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: Cell<u64>,
}

#[derive(Clone)]
pub struct Model(Rc<Inner>);

/// The seconds between two reads: the choice in Settings, and never less than GitHub asked for.
pub fn interval(setting: u32, github_wait: f64) -> u32 {
    setting.max(github_wait.ceil().clamp(0.0, f64::from(u32::MAX)) as u32)
}

/// "GitHub did not accept one thread, so it was put back."
pub fn put_back_text(count: usize) -> String {
    let service = atlas_github::hosts::service();
    tr_nf!(
        "{service} did not accept one thread, so it was put back.",
        "{service} did not accept {count} threads, so they were put back.",
        count,
        service = service
    )
}

impl Model {
    fn new() -> Self {
        Self(Rc::new(Inner {
            items: RefCell::new(Rc::default()),
            etag: RefCell::new(None),
            wait: Cell::new(60.0),
            loaded: Cell::new(false),
            refreshed: Cell::new(None),
            error: RefCell::new(None),
            loading: Cell::new(false),
            signed_in: Cell::new(false),
            last_try: Cell::new(None),
            cancel: RefCell::new(None),
            listeners: RefCell::default(),
            next: Cell::new(1),
        }))
    }

    pub fn items(&self) -> Rc<Vec<Notification>> {
        self.0.items.borrow().clone()
    }

    /// Whether a read has worked since sign-in, so that an empty list means an empty inbox.
    pub fn loaded(&self) -> bool {
        self.0.loaded.get()
    }

    /// Unix seconds of the last read that worked.
    pub fn refreshed(&self) -> Option<i64> {
        self.0.refreshed.get()
    }

    pub fn error(&self) -> Option<String> {
        self.0.error.borrow().clone()
    }

    pub fn loading(&self) -> bool {
        self.0.loading.get()
    }

    /// What the inbox gathers and shows, from the settings of the Inbox pane.
    pub fn scope(&self) -> InboxScope {
        settings::shared().inbox_scope()
    }

    /// The threads the settings do not leave out. `items` holds all that GitHub sent, for the page that can show the hidden ones.
    pub fn shown(&self) -> Rc<Vec<Notification>> {
        Rc::new(self.scope().shown(&self.0.items.borrow()))
    }

    /// How many threads the settings leave out of the list.
    pub fn hidden_count(&self) -> usize {
        self.scope().hidden_count(&self.0.items.borrow())
    }

    /// The threads the count of what needs the user counts: the shown ones, or with the narrow count only those that ask something.
    pub fn counted(&self) -> Vec<Notification> {
        self.scope().counted(&self.0.items.borrow())
    }

    /// The figures of the shown threads: the badge of the sidebar follows the list.
    pub fn summary(&self) -> InboxSummary {
        summarize_inbox(&self.shown())
    }

    /// What waits for the user, once however many places say it: the pull requests that need them and the unread threads that are not
    /// about those.
    pub fn attention(&self, sections: Option<&SectionMap>) -> Attention {
        summarize_attention(sections, &unread_threads(&self.counted()))
    }

    pub fn connect(&self, listener: impl Fn() + 'static) -> u64 {
        let id = self.0.next.replace(self.0.next.get() + 1);
        self.0.listeners.borrow_mut().push((id, Rc::new(listener)));
        id
    }

    pub fn disconnect(&self, id: u64) {
        self.0.listeners.borrow_mut().retain(|(known, _)| *known != id);
    }

    fn notify(&self) {
        let listeners: Vec<Listener> = self.0.listeners.borrow().iter().map(|(_, listener)| listener.clone()).collect();
        for listener in listeners {
            listener();
        }
    }

    fn clear(&self) {
        if let Some(cancel) = self.0.cancel.take() {
            cancel.cancel();
        }
        self.0.items.replace(Rc::default());
        self.0.etag.replace(None);
        self.0.wait.set(60.0);
        self.0.loaded.set(false);
        self.0.refreshed.set(None);
        self.0.error.replace(None);
        self.0.loading.set(false);
        self.0.last_try.set(None);
    }

    /// Reads the inbox now, with the ETag of the last read, so that an inbox that did not change costs nothing. One read at a time;
    /// nothing when nobody is signed in.
    pub fn refresh(&self) {
        let Some(link) = github::session().link() else { return };
        if self.0.loading.get() {
            return;
        }
        self.0.loading.set(true);
        self.0.last_try.set(Some(now_secs()));
        let cancel = CancelToken::new();
        self.0.cancel.replace(Some(cancel.clone()));
        let etag = self.0.etag.borrow().clone();
        let mode = self.scope().mode;
        self.notify();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let job = gio::spawn_blocking({
                let cancel = cancel.clone();
                move || -> Result<Poll, GitHubError> {
                    poll_notifications(&link.client()?.with_cancel(cancel), etag.as_deref(), mode)
                }
            });
            let done = job.await;
            this.finish(&cancel, done);
        });
    }

    fn finish(&self, cancel: &CancelToken, done: Result<Result<Poll, GitHubError>, Box<dyn std::any::Any + Send>>) {
        // Signed out while it was reading: what came back belongs to nobody.
        if cancel.is_cancelled() {
            return;
        }
        self.0.cancel.replace(None);
        self.0.loading.set(false);
        match done {
            Ok(Ok(Poll::Unchanged { interval })) => {
                self.0.wait.set(interval);
                self.read_worked();
            }
            Ok(Ok(Poll::Updated { mut items, etag, interval })) => {
                items.sort_by(newest_first);
                self.0.items.replace(Rc::new(items));
                self.0.etag.replace(etag);
                self.0.wait.set(interval);
                self.read_worked();
            }
            Ok(Err(GitHubError::Cancelled)) => {}
            // A refused token is useless: the session drops it, and the listener below clears what was read with it.
            Ok(Err(GitHubError::Rejected)) => return github::session().reject(),
            Ok(Err(error)) => {
                github::session().report_saml(Source::Inbox, error == GitHubError::Saml);
                self.0.error.replace(Some(error.message()));
            }
            Err(_) => {
                self.0.error.replace(Some(tr("Reading the notifications failed unexpectedly.")));
            }
        }
        self.notify();
    }

    /// Another thing was asked of GitHub: what was read for the old question is dropped, with its ETag, and the new one is asked now.
    fn mode_changed(&self) {
        if let Some(cancel) = self.0.cancel.take() {
            cancel.cancel();
        }
        self.0.loading.set(false);
        self.0.etag.replace(None);
        self.refresh();
    }

    fn read_worked(&self) {
        github::session().report_saml(Source::Inbox, false);
        self.0.loaded.set(true);
        self.0.refreshed.set(Some(now_secs()));
        self.0.error.replace(None);
    }

    /// Opens the thread in the browser. Reading it there marks it read, so it is marked here too, at once, and put back if GitHub
    /// refuses.
    pub fn open(&self, id: &str) {
        let Some(item) = self.items().iter().find(|item| item.id == id).cloned() else { return };
        github::open_uri(&item.web_url);
        if !item.unread {
            return;
        }
        self.set_unread(id, false);
        let Some(link) = github::session().link() else { return };
        let (this, id) = (self.clone(), id.to_string());
        glib::spawn_future_local(async move {
            let job = gio::spawn_blocking({
                let id = id.clone();
                move || mark_read(&link.client()?, &id)
            });
            match job.await {
                Ok(Ok(())) => {}
                Ok(Err(GitHubError::Rejected)) => github::session().reject(),
                Ok(Err(error)) => {
                    this.set_unread(&id, true);
                    this.0.error.replace(Some(error.message()));
                    this.notify();
                }
                Err(_) => this.set_unread(&id, true),
            }
        });
    }

    fn set_unread(&self, id: &str, unread: bool) {
        let mut items = self.0.items.borrow_mut();
        if let Some(item) = Rc::make_mut(&mut items).iter_mut().find(|item| item.id == id) {
            item.unread = unread;
        }
        drop(items);
        self.notify();
    }

    /// Takes the threads out of the inbox at once and asks GitHub to do it, a few at a time; the ones GitHub refuses are put back.
    /// `mute` ignores a thread first, so that it does not come back.
    pub fn done(&self, ids: &[String], mute: bool) {
        let Some(link) = github::session().link() else { return };
        let removed: Vec<Notification> = self.items().iter().filter(|item| ids.contains(&item.id)).cloned().collect();
        if removed.is_empty() {
            return;
        }
        self.0.items.replace(Rc::new(self.items().iter().filter(|item| !ids.contains(&item.id)).cloned().collect()));
        self.notify();
        let (this, thread_ids) = (self.clone(), removed.iter().map(|item| item.id.clone()).collect::<Vec<_>>());
        glib::spawn_future_local(async move {
            let job = gio::spawn_blocking(move || -> Vec<Option<GitHubError>> {
                let client = match link.client() {
                    Ok(client) => client,
                    Err(error) => return thread_ids.iter().map(|_| Some(error.clone())).collect(),
                };
                let work = |id: &String| -> Result<Option<GitHubError>, ()> {
                    let sent = if mute {
                        mute_thread(&client, id).and_then(|()| mark_done(&client, id))
                    } else {
                        mark_done(&client, id)
                    };
                    Ok(sent.err())
                };
                map_concurrently(&thread_ids, WRITES_AT_ONCE, work).unwrap_or_default()
            });
            let outcomes = job.await.unwrap_or_default();
            this.settled(removed, &outcomes);
        });
    }

    fn settled(&self, removed: Vec<Notification>, outcomes: &[Option<GitHubError>]) {
        if outcomes.iter().flatten().any(|error| *error == GitHubError::Rejected) {
            return github::session().reject();
        }
        // A job that did not come back at all counts as refused.
        let refused: Vec<Notification> = removed
            .into_iter()
            .enumerate()
            .filter(|(index, _)| outcomes.get(*index).is_none_or(Option::is_some))
            .map(|(_, item)| item)
            .collect();
        if refused.is_empty() {
            self.0.error.replace(None);
        } else {
            let mut all: Vec<Notification> = self.items().as_ref().clone();
            all.extend(refused.iter().cloned());
            all.sort_by(newest_first);
            self.0.items.replace(Rc::new(all));
            // What GitHub holds is not what the ETag was made from any more.
            self.0.etag.replace(None);
            self.0.error.replace(Some(put_back_text(refused.len())));
        }
        self.notify();
    }

    fn follow(&self, state: &State) {
        match state {
            State::SignedIn(_) => {
                if !self.0.signed_in.replace(true) {
                    self.refresh();
                }
            }
            State::SignedOut(_) => {
                self.0.signed_in.set(false);
                self.clear();
                self.notify();
            }
            State::Checking => {}
        }
    }

    fn tick(&self) {
        let wait = interval(settings::shared().inbox_refresh(), self.0.wait.get());
        if self.0.signed_in.get() && !self.0.loading.get() && due(self.0.last_try.get(), now_secs(), wait) {
            self.refresh();
        }
    }
}

thread_local! {
    static SHARED: Model = start();
}

fn start() -> Model {
    let model = Model::new();
    github::session().connect({
        let model = model.clone();
        move |state| model.follow(state)
    });
    glib::timeout_add_seconds_local(TICK_SECONDS, {
        let model = model.clone();
        move || {
            model.tick();
            glib::ControlFlow::Continue
        }
    });
    // The mode changes what is asked of GitHub; the rest only changes what is shown and counted of what is held.
    let settings = settings::shared();
    settings.connect_inbox_mode_notify({
        let model = model.clone();
        move |_| model.mode_changed()
    });
    settings.connect_inbox_hidden_reasons_notify({
        let model = model.clone();
        move |_| model.notify()
    });
    settings.connect_inbox_hidden_places_notify({
        let model = model.clone();
        move |_| model.notify()
    });
    settings.connect_inbox_count_own_notify({
        let model = model.clone();
        move |_| model.notify()
    });
    // The account may be signed in already, from the saved token.
    model.follow(&github::session().state());
    model
}

/// The notifications of this process. The first call starts following the account.
pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interval_is_the_setting_and_never_less_than_github_asked() {
        assert_eq!(interval(60, 60.0), 60);
        assert_eq!(interval(60, 90.0), 90);
        assert_eq!(interval(60, 60.2), 61, "a part of a second counts as a whole one");
        assert_eq!(interval(300, 60.0), 300);
        assert_eq!(interval(60, 0.0), 60);
        assert_eq!(interval(60, f64::MAX), u32::MAX);
        assert_eq!(interval(60, -5.0), 60);
    }

    #[test]
    fn the_put_back_note_agrees_with_the_number() {
        assert_eq!(put_back_text(1), "GitHub did not accept one thread, so it was put back.");
        assert_eq!(put_back_text(3), "GitHub did not accept 3 threads, so they were put back.");
    }
}

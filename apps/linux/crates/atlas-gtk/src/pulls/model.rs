//! The pull requests of the signed-in account, one copy for the whole process: read on a worker, grouped here, and read again on the
//! interval in the settings. The windows only listen. The reading starts at sign-in and stops at sign-out.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use atlas_core::{CancelToken, Git};
use atlas_github::GitHubError;
use atlas_github::fetch_pull_requests::{FetchResult, FetchScope, fetch_pull_requests};
use atlas_github::pull_request::ChecksState;
use atlas_github::repo_names::read_remote_slugs;
use atlas_github::scopes::STALE_DAYS;
use atlas_github::sections::{SectionMap, group_pull_requests};
use gtk::{gio, glib};

use super::pace::Pace;
use crate::github::{self, Link, Source, State};
use crate::i18n::{n_, tr};
use crate::poll::{TICK_SECONDS, due, now_secs};
use crate::settings;

pub const SAML_NOTE: &str =
    n_("Some organisations need the token authorised for SAML single sign-on, so their pull requests are missing.");

type Listener = Rc<dyn Fn()>;

struct Loaded {
    result: FetchResult,
    // Lower-case `owner/name` of each open repository on this host, with where it is.
    local: HashMap<String, PathBuf>,
}

struct Inner {
    sections: RefCell<Option<Rc<SectionMap>>>,
    refreshed: Cell<Option<i64>>,
    error: RefCell<Option<String>>,
    note: RefCell<Option<String>>,
    loading: Cell<bool>,
    signed_in: Cell<bool>,
    last_try: Cell<Option<i64>>,
    pace: RefCell<Pace>,
    local: RefCell<HashMap<String, PathBuf>>,
    cancel: RefCell<Option<CancelToken>>,
    paths: RefCell<Box<dyn Fn() -> Vec<PathBuf>>>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: Cell<u64>,
}

#[derive(Clone)]
pub struct Model(Rc<Inner>);

// Off the UI thread.
fn load(link: &Link, cancel: &CancelToken, paths: &[PathBuf]) -> Result<Loaded, GitHubError> {
    let client = link.client()?.with_cancel(cancel.clone());
    let result = fetch_pull_requests(&client, &FetchScope::default())?;
    let mut local = HashMap::new();
    for path in paths {
        for slug in read_remote_slugs(&Git::new(path).with_cancel(cancel.clone()), link.host()) {
            local.insert(slug.to_lowercase(), path.clone());
        }
    }
    Ok(Loaded { result, local })
}

impl Model {
    fn new() -> Self {
        Self(Rc::new(Inner {
            sections: RefCell::new(None),
            refreshed: Cell::new(None),
            error: RefCell::new(None),
            note: RefCell::new(None),
            loading: Cell::new(false),
            signed_in: Cell::new(false),
            last_try: Cell::new(None),
            pace: RefCell::default(),
            local: RefCell::default(),
            cancel: RefCell::new(None),
            paths: RefCell::new(Box::new(Vec::new)),
            listeners: RefCell::default(),
            next: Cell::new(1),
        }))
    }

    pub fn sections(&self) -> Option<Rc<SectionMap>> {
        self.0.sections.borrow().clone()
    }

    /// Unix seconds of the last read that worked.
    pub fn refreshed(&self) -> Option<i64> {
        self.0.refreshed.get()
    }

    pub fn error(&self) -> Option<String> {
        self.0.error.borrow().clone()
    }

    pub fn note(&self) -> Option<String> {
        self.0.note.borrow().clone()
    }

    pub fn loading(&self) -> bool {
        self.0.loading.get()
    }

    /// Where the repository `owner/name` is open, if it is.
    pub fn local_path(&self, slug: &str) -> Option<PathBuf> {
        self.0.local.borrow().get(&slug.to_lowercase()).cloned()
    }

    /// Tells how to find the repositories that are open, for "Show in Graph".
    pub fn set_paths(&self, paths: impl Fn() -> Vec<PathBuf> + 'static) {
        let _ = self.0.paths.replace(Box::new(paths));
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
        self.0.sections.replace(None);
        self.0.refreshed.set(None);
        self.0.error.replace(None);
        self.0.note.replace(None);
        self.0.loading.set(false);
        self.0.last_try.set(None);
        self.0.local.replace(HashMap::new());
    }

    /// Reads the pull requests now. One read at a time; nothing when nobody is signed in.
    pub fn refresh(&self) {
        let Some(link) = github::session().link() else { return };
        if self.0.loading.get() {
            return;
        }
        self.0.loading.set(true);
        self.0.last_try.set(Some(now_secs()));
        let cancel = CancelToken::new();
        self.0.cancel.replace(Some(cancel.clone()));
        self.notify();
        let paths = (self.0.paths.borrow())();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let job = gio::spawn_blocking({
                let cancel = cancel.clone();
                move || load(&link, &cancel, &paths)
            });
            let done = job.await;
            this.finish(&cancel, done);
        });
    }

    fn finish(&self, cancel: &CancelToken, done: Result<Result<Loaded, GitHubError>, Box<dyn std::any::Any + Send>>) {
        // Signed out while it was reading: what came back belongs to nobody.
        if cancel.is_cancelled() {
            return;
        }
        self.0.cancel.replace(None);
        self.0.loading.set(false);
        match done {
            Ok(Ok(loaded)) => {
                let FetchResult { mine, review, warnings, saml_blocked } = loaded.result;
                github::session().report_saml(Source::Pulls, saml_blocked);
                self.0
                    .pace
                    .borrow_mut()
                    .seen(mine.iter().filter(|pr| pr.checks == ChecksState::Pending).count(), now_secs());
                let sections = group_pull_requests(&mine, &review, STALE_DAYS, false, glib::real_time() / 1000);
                self.0.sections.replace(Some(Rc::new(sections)));
                self.0.refreshed.set(Some(now_secs()));
                self.0.error.replace(None);
                self.0.note.replace(if saml_blocked { Some(tr(SAML_NOTE)) } else { warnings.first().cloned() });
                self.0.local.replace(loaded.local);
            }
            Ok(Err(GitHubError::Cancelled)) => {}
            // A refused token is useless: the session drops it, and the listener below clears what was read with it.
            Ok(Err(GitHubError::Rejected)) => return github::session().reject(),
            Ok(Err(error)) => {
                github::session().report_saml(Source::Pulls, error == GitHubError::Saml);
                self.0.error.replace(Some(error.message()));
            }
            Err(_) => {
                self.0.error.replace(Some(tr("Reading the pull requests failed unexpectedly.")));
            }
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
        let now = now_secs();
        let wait =
            self.0.pace.borrow().interval(settings::shared().pulls_refresh(), now, self.0.error.borrow().is_some());
        if self.0.signed_in.get() && !self.0.loading.get() && due(self.0.last_try.get(), now, wait) {
            self.refresh();
        }
    }

    /// A push has ended: the list is read now and then every 20 seconds for ten minutes, for the checks and the pull request to come.
    pub fn pushed(&self) {
        self.0.pace.borrow_mut().pushed(now_secs());
        self.refresh();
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
    // The account may be signed in already, from the saved token.
    model.follow(&github::session().state());
    model
}

/// The pull requests of this process. The first call starts following the account.
pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

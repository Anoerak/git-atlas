//! The GitHub account of this process: signed out, checking or signed in. It lives on the main thread; the keyring and the network
//! run on workers, and one action runs at a time (the dialog turns its buttons off while one does, and the calls here ignore a second).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use atlas_github::account::{self, Account, Restored};
use atlas_github::{Client, Endpoints, GitHubError, TokenStore};
use gtk::{gio, glib};

use super::secret::SecretStore;
use super::transport::SoupTransport;
use crate::settings;

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// The reason, when there is something to say.
    SignedOut(Option<String>),
    Checking,
    SignedIn(Account),
}

type Listener = Rc<dyn Fn(&State)>;

struct Inner {
    state: RefCell<State>,
    store: Arc<dyn TokenStore>,
    // A local stand-in server instead of GitHub, for debug builds only.
    base: Option<String>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: Cell<u64>,
}

#[derive(Clone)]
pub struct Session(Rc<Inner>);

/// What a worker needs to talk to GitHub as the signed-in account. The token is read from the Secret Service when a client is made, so
/// that it is held only for the time of a call.
#[derive(Clone)]
pub struct Link {
    store: Arc<dyn TokenStore>,
    base: Option<String>,
    host: String,
}

impl Link {
    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn client(&self) -> Result<Client, GitHubError> {
        match self.store.read(&self.host) {
            Ok(Some(token)) => Ok(client_maker(self.base.clone())(&self.host, token)),
            Ok(None) => Err(GitHubError::NotSignedIn),
            Err(error) => Err(GitHubError::Api(format!("The Secret Service could not be read: {error}"))),
        }
    }
}

fn client_maker(base: Option<String>) -> impl Fn(&str, String) -> Client + Send + 'static {
    move |host, token| Client::new(Endpoints::new(host, base.as_deref()), Box::new(SoupTransport), move || Some(token.clone()))
}

impl Session {
    pub fn new(store: Arc<dyn TokenStore>, base: Option<String>) -> Self {
        Self(Rc::new(Inner { state: RefCell::new(State::SignedOut(None)), store, base, listeners: RefCell::default(), next: Cell::new(1) }))
    }

    pub fn state(&self) -> State {
        self.0.state.borrow().clone()
    }

    /// Calls `listener` with the new state after every change. Returns what `disconnect` takes.
    pub fn connect(&self, listener: impl Fn(&State) + 'static) -> u64 {
        let id = self.0.next.replace(self.0.next.get() + 1);
        self.0.listeners.borrow_mut().push((id, Rc::new(listener)));
        id
    }

    pub fn disconnect(&self, id: u64) {
        self.0.listeners.borrow_mut().retain(|(known, _)| *known != id);
    }

    fn set(&self, state: State) {
        self.0.state.replace(state.clone());
        let listeners: Vec<Listener> = self.0.listeners.borrow().iter().map(|(_, listener)| listener.clone()).collect();
        for listener in listeners {
            listener(&state);
        }
    }

    /// Picks up the token saved by an earlier sign-in. Without a host in the settings nothing was ever signed in, and the keyring is
    /// not asked: an unlock prompt for someone who never used GitHub here would be a surprise.
    pub fn restore(&self) {
        let host = settings::shared().github_host();
        if host.is_empty() || self.state() == State::Checking {
            return;
        }
        self.set(State::Checking);
        let (store, base, this) = (self.0.store.clone(), self.0.base.clone(), self.clone());
        glib::spawn_future_local(async move {
            let done = gio::spawn_blocking(move || account::restore(&*store, &client_maker(base), &host)).await;
            this.set(match done {
                Ok(Restored::SignedIn(account)) => State::SignedIn(account),
                Ok(Restored::SignedOut(reason)) => State::SignedOut(reason),
                Err(_) => State::SignedOut(Some("Looking for the saved sign-in failed unexpectedly.".into())),
            });
        });
    }

    pub fn sign_in(&self, host_text: String, token: String) {
        if self.state() == State::Checking {
            return;
        }
        self.set(State::Checking);
        let (store, base, this) = (self.0.store.clone(), self.0.base.clone(), self.clone());
        glib::spawn_future_local(async move {
            let done = gio::spawn_blocking(move || account::sign_in(&*store, &client_maker(base), &host_text, &token)).await;
            match done {
                Ok(Ok(account)) => {
                    let settings = settings::shared();
                    settings.set_github_host(account.host.clone());
                    if let Err(message) = settings.save() {
                        eprintln!("git-atlas: could not save the settings: {message}");
                    }
                    this.set(State::SignedIn(account));
                }
                Ok(Err(message)) => this.set(State::SignedOut(Some(message))),
                Err(_) => this.set(State::SignedOut(Some("Signing in failed unexpectedly.".into()))),
            }
        });
    }

    /// The way to GitHub of the account that is signed in now.
    pub fn link(&self) -> Option<Link> {
        match self.state() {
            State::SignedIn(account) => Some(Link { store: self.0.store.clone(), base: self.0.base.clone(), host: account.host }),
            _ => None,
        }
    }

    pub fn sign_out(&self) {
        self.leave(None);
    }

    /// GitHub refused the token: it is useless, so it is dropped and the dialog says why.
    pub fn reject(&self) {
        self.leave(Some("GitHub rejected the token. Create a new one and sign in again.".into()));
    }

    fn leave(&self, reason: Option<String>) {
        let State::SignedIn(account) = self.state() else { return };
        self.set(State::Checking);
        let (store, this) = (self.0.store.clone(), self.clone());
        glib::spawn_future_local(async move {
            let done = gio::spawn_blocking(move || account::sign_out(&*store, &account.host)).await;
            this.set(State::SignedOut(match done {
                Ok(Ok(())) => reason,
                Ok(Err(error)) => Some(format!("Signed out, but the Secret Service could not remove the token: {error}")),
                Err(_) => Some("Signing out failed unexpectedly.".into()),
            }));
        });
    }
}

thread_local! {
    static SHARED: Session = standard();
}

// A debug build can be pointed at a local stand-in server. The release build never reads the variable, and a stand-in keeps its
// token under another name, so that it never meets a real one.
fn standard() -> Session {
    let base = if cfg!(debug_assertions) { std::env::var("GIT_ATLAS_GITHUB_BASE").ok().filter(|text| !text.is_empty()) } else { None };
    let service = if base.is_some() { "git-atlas-stand-in" } else { "git-atlas" };
    Session::new(Arc::new(SecretStore::new(service)), base)
}

/// The session of this process.
pub fn shared() -> Session {
    SHARED.with(Session::clone)
}

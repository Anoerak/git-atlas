//! The GitHub account of this process: signed out, checking or signed in. It lives on the main thread; the keyring and the network
//! run on workers, and one action runs at a time (the dialog turns its buttons off while one does, and the calls here ignore a second).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use atlas_core::CancelToken;
use atlas_github::account::{self, Account, Restored};
use atlas_github::client::sleep_until_cancelled;
use atlas_github::device_flow::{DeviceFlow, DeviceFlowError, scope};
use atlas_github::{Client, Endpoints, GitHubError, TokenStore};
use gtk::{gio, glib};

use super::secret::SecretStore;
use super::transport::SoupTransport;
use crate::i18n::{tr, tr_f};
use crate::settings;

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// The reason, when there is something to say.
    SignedOut(Option<String>),
    Checking,
    SignedIn(Account),
}

/// The code of a sign-in with the browser, to type on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    pub user_code: String,
    pub url: String,
    pub host: String,
}

/// A sign-in with the browser: GitHub is asked for a code, then the person approves it on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Device {
    None,
    Asking,
    Waiting(Code),
}

/// What read GitHub and may have been refused by single sign-on: the pull requests, the notifications.
#[derive(Debug, Clone, Copy)]
pub enum Source {
    Pulls = 1,
    Inbox = 2,
}

struct Running {
    id: u64,
    cancel: CancelToken,
    code: Option<Code>,
}

type Listener = Rc<dyn Fn(&State)>;

struct Inner {
    state: RefCell<State>,
    store: Arc<dyn TokenStore>,
    // A local stand-in server instead of GitHub, for debug builds only.
    base: Option<String>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: Cell<u64>,
    device: RefCell<Option<Running>>,
    device_ids: Cell<u64>,
    // Bits of `Source`: a read that SAML single sign-on refused, in whole or in part.
    saml: Cell<u8>,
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
            Err(error) => Err(GitHubError::Api(tr_f!("The Secret Service could not be read: {error}", error = error))),
        }
    }
}

fn client_maker(base: Option<String>) -> impl Fn(&str, String) -> Client + Send + 'static {
    move |host, token| {
        Client::new(Endpoints::new(host, base.as_deref()), Box::new(SoupTransport), move || Some(token.clone()))
    }
}

impl Session {
    pub fn new(store: Arc<dyn TokenStore>, base: Option<String>) -> Self {
        Self(Rc::new(Inner {
            state: RefCell::new(State::SignedOut(None)),
            store,
            base,
            listeners: RefCell::default(),
            next: Cell::new(1),
            device: RefCell::default(),
            device_ids: Cell::new(0),
            saml: Cell::new(0),
        }))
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
        if !matches!(state, State::SignedIn(_)) {
            self.0.saml.set(0);
        }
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
                Err(_) => State::SignedOut(Some(tr("Looking for the saved sign-in failed unexpectedly."))),
            });
        });
    }

    pub fn sign_in(&self, host_text: String, token: String) {
        if self.state() == State::Checking {
            return;
        }
        self.cancel_device();
        self.set(State::Checking);
        let (store, base, this) = (self.0.store.clone(), self.0.base.clone(), self.clone());
        glib::spawn_future_local(async move {
            let done =
                gio::spawn_blocking(move || account::sign_in(&*store, &client_maker(base), &host_text, &token)).await;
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
                Err(_) => this.set(State::SignedOut(Some(tr("Signing in failed unexpectedly.")))),
            }
        });
    }

    /// The way to GitHub of the account that is signed in now.
    pub fn link(&self) -> Option<Link> {
        match self.state() {
            State::SignedIn(account) => {
                Some(Link { store: self.0.store.clone(), base: self.0.base.clone(), host: account.host })
            }
            _ => None,
        }
    }

    pub fn sign_out(&self) {
        self.cancel_device();
        self.leave(None);
    }

    /// Whether a read of `source` was refused by single sign-on; the pages tell it after each read.
    pub fn report_saml(&self, source: Source, blocked: bool) {
        let before = self.needs_sso();
        let bits = self.0.saml.get();
        self.0.saml.set(if blocked { bits | source as u8 } else { bits & !(source as u8) });
        if self.needs_sso() != before {
            self.set(self.state());
        }
    }

    /// The token needs authorising for an organisation: GitHub said so when it was checked, or a read was refused.
    pub fn needs_sso(&self) -> bool {
        self.0.saml.get() != 0
            || matches!(&*self.0.state.borrow(), State::SignedIn(account) if account.info.sso_required)
    }

    /// Where to authorise the token: the link GitHub gave, else the page of the host's tokens.
    pub fn sso_url(&self) -> Option<String> {
        match &*self.0.state.borrow() {
            State::SignedIn(account) => {
                Some(account.info.sso_url.clone().unwrap_or_else(|| Endpoints::new(&account.host, None).tokens_page()))
            }
            _ => None,
        }
    }

    pub fn device(&self) -> Device {
        match &*self.0.device.borrow() {
            None => Device::None,
            Some(Running { code: None, .. }) => Device::Asking,
            Some(Running { code: Some(code), .. }) => Device::Waiting(code.clone()),
        }
    }

    pub fn cancel_device(&self) {
        if let Some(running) = self.0.device.take() {
            running.cancel.cancel();
            self.0.device_ids.set(self.0.device_ids.get() + 1);
            self.set(self.state());
        }
    }

    /// Signs in with the browser, as an OAuth app with the device flow on: a code to approve on the host, then the token comes back.
    pub fn start_device(&self, host_text: String) {
        if !matches!(self.state(), State::SignedOut(_)) || self.device() != Device::None {
            return;
        }
        let client_id = settings::shared().github_client_id();
        if client_id.is_empty() {
            return self.set(State::SignedOut(Some(tr(
                "Enter an OAuth app client ID in Settings to sign in with the browser.",
            ))));
        }
        let host = account::host_or_default(&host_text);
        let (id, cancel) = (self.0.device_ids.get() + 1, CancelToken::new());
        self.0.device_ids.set(id);
        self.0.device.replace(Some(Running { id, cancel: cancel.clone(), code: None }));
        self.set(self.state());
        let (base, this, scope) =
            (self.0.base.clone(), self.clone(), scope(crate::settings::shared().github_projects()));
        glib::spawn_future_local(async move {
            let asked = gio::spawn_blocking({
                let (host, client_id, base, cancel) = (host.clone(), client_id.clone(), base.clone(), cancel.clone());
                move || {
                    let endpoints = Endpoints::new(&host, base.as_deref());
                    DeviceFlow { endpoints: &endpoints, client_id: &client_id, transport: &SoupTransport }
                        .start(&scope, &cancel)
                }
            })
            .await;
            let code = match asked {
                Ok(Ok(code)) => code,
                Ok(Err(error)) => return this.device_ended(id, Some(error)),
                Err(_) => {
                    return this.device_ended(
                        id,
                        Some(DeviceFlowError::Failed(tr("Signing in with the browser failed unexpectedly."))),
                    );
                }
            };
            if cancel.is_cancelled() {
                return this.device_ended(id, None);
            }
            let shown =
                Code { user_code: code.user_code.clone(), url: code.verification_url.clone(), host: host.clone() };
            this.0.device.replace(Some(Running { id, cancel: cancel.clone(), code: Some(shown) }));
            this.set(this.state());
            // A stand-in server has no browser page to show.
            if base.is_none() {
                super::open_uri(&code.verification_url);
            }
            let polled = gio::spawn_blocking({
                let (host, client_id, base, cancel) = (host.clone(), client_id.clone(), base.clone(), cancel.clone());
                move || {
                    let endpoints = Endpoints::new(&host, base.as_deref());
                    DeviceFlow { endpoints: &endpoints, client_id: &client_id, transport: &SoupTransport }.token(
                        &code,
                        &cancel,
                        sleep_until_cancelled,
                    )
                }
            })
            .await;
            match polled {
                Ok(Ok(token)) if this.device_current(id) => {
                    this.0.device.replace(None);
                    this.sign_in(host, token);
                }
                Ok(Ok(_)) => {}
                Ok(Err(error)) => this.device_ended(id, Some(error)),
                Err(_) => this.device_ended(
                    id,
                    Some(DeviceFlowError::Failed(tr("Signing in with the browser failed unexpectedly."))),
                ),
            }
        });
    }

    fn device_current(&self, id: u64) -> bool {
        self.0.device.borrow().as_ref().is_some_and(|running| running.id == id)
    }

    // A sign-in that was cancelled, and so replaced or dropped, has nothing to say.
    fn device_ended(&self, id: u64, error: Option<DeviceFlowError>) {
        if !self.device_current(id) {
            return;
        }
        self.0.device.replace(None);
        match error {
            Some(error) if error != DeviceFlowError::Cancelled => self.set(State::SignedOut(Some(error.message()))),
            _ => self.set(self.state()),
        }
    }

    /// The service refused the token: it is useless, so it is dropped and the dialog says why.
    pub fn reject(&self) {
        self.leave(Some(tr_f!(
            "{service} rejected the token. Create a new one and sign in again.",
            service = atlas_github::hosts::service()
        )));
    }

    fn leave(&self, reason: Option<String>) {
        let State::SignedIn(account) = self.state() else { return };
        self.set(State::Checking);
        let (store, this) = (self.0.store.clone(), self.clone());
        glib::spawn_future_local(async move {
            let done = gio::spawn_blocking(move || account::sign_out(&*store, &account.host)).await;
            this.set(State::SignedOut(match done {
                Ok(Ok(())) => reason,
                Ok(Err(error)) => {
                    Some(tr_f!("Signed out, but the Secret Service could not remove the token: {error}", error = error))
                }
                Err(_) => Some(tr("Signing out failed unexpectedly.")),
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
    let base = if cfg!(debug_assertions) {
        std::env::var("GIT_ATLAS_GITHUB_BASE").ok().filter(|text| !text.is_empty())
    } else {
        None
    };
    let service = if base.is_some() { "git-atlas-stand-in" } else { "git-atlas" };
    Session::new(Arc::new(SecretStore::new(service)), base)
}

/// The session of this process.
pub fn shared() -> Session {
    SHARED.with(Session::clone)
}

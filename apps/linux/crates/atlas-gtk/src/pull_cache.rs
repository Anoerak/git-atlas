//! What the window knows of one pull request apart from its row in a list: one copy per `owner/name#number` for the whole process, read on a
//! worker. A pull request that was read lately is not read again when it is selected again, so moving through the rows costs one read each.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use atlas_core::CancelToken;
use atlas_github::{Client, GitHubError};
use gtk::{gio, glib};

use crate::github::{self, State};
use crate::i18n::{tr, tr_f};
use crate::poll::{due, now_secs};

type Listener = Rc<dyn Fn()>;

/// What differs between the things kept: how to read one, how long a read stays good, and what to say when it fails.
/// What a pull request that the service does not know, or the token cannot see, says.
pub fn missing() -> String {
    tr_f!("{service} has no such pull request, or the token cannot see it.", service = atlas_github::hosts::service())
}

pub struct Config<T> {
    pub fetch: fn(&Client, &str, i64) -> Result<Option<T>, GitHubError>,
    pub max_age: u32,
    /// How many reads stay in memory. The oldest read goes first. For what is large, such as the patches of a pull request.
    pub keep: usize,
    pub missing: fn() -> String,
    pub failed: &'static str,
}

struct Slot<T> {
    value: Option<Rc<T>>,
    error: Option<String>,
    // Unix seconds of the last try, a failed one too.
    tried: Option<i64>,
    loading: bool,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self { value: None, error: None, tried: None, loading: false }
    }
}

/// What is known about one pull request now: the last read, and the reason the last try failed, if it did.
pub struct Known<T> {
    pub value: Option<Rc<T>>,
    pub error: Option<String>,
}

impl<T> Clone for Known<T> {
    fn clone(&self) -> Self {
        Self { value: self.value.clone(), error: self.error.clone() }
    }
}

impl<T> Default for Known<T> {
    fn default() -> Self {
        Self { value: None, error: None }
    }
}

struct Inner<T> {
    config: Config<T>,
    slots: RefCell<HashMap<String, Slot<T>>>,
    cancel: RefCell<CancelToken>,
    signed_in: Cell<bool>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next: Cell<u64>,
}

pub struct Cache<T>(Rc<Inner<T>>);

impl<T> Clone for Cache<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

fn key(repo: &str, number: i64) -> String {
    format!("{repo}#{number}")
}

/// Drops the reads past `keep`, oldest first. The one just read stays, and so does one that is being read.
fn trim<T>(slots: &mut HashMap<String, Slot<T>>, keep: usize, newest: &str) {
    while slots.values().filter(|slot| slot.value.is_some()).count() > keep.max(1) {
        let oldest = slots
            .iter()
            .filter(|(key, slot)| key.as_str() != newest && slot.value.is_some() && !slot.loading)
            .min_by_key(|(_, slot)| slot.tried)
            .map(|(key, _)| key.clone());
        match oldest {
            Some(key) => {
                slots.remove(&key);
            }
            None => break,
        }
    }
}

impl<T: Send + 'static> Cache<T> {
    /// A cache that follows the account: signing out cancels what is being read and forgets what was read.
    pub fn start(config: Config<T>) -> Self {
        let cache = Self(Rc::new(Inner {
            config,
            slots: RefCell::default(),
            cancel: RefCell::new(CancelToken::new()),
            signed_in: Cell::new(false),
            listeners: RefCell::default(),
            next: Cell::new(1),
        }));
        github::session().connect({
            let cache = cache.clone();
            move |state| cache.follow(state)
        });
        cache.follow(&github::session().state());
        cache
    }

    pub fn known(&self, repo: &str, number: i64) -> Known<T> {
        self.0
            .slots
            .borrow()
            .get(&key(repo, number))
            .map(|slot| Known { value: slot.value.clone(), error: slot.error.clone() })
            .unwrap_or_default()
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

    /// Reads the pull request unless it was read lately. `force` reads it anyway, as the refresh of the one that is open does.
    pub fn load(&self, repo: &str, number: i64, force: bool) {
        let Some(link) = github::session().link() else { return };
        let key = key(repo, number);
        {
            let mut slots = self.0.slots.borrow_mut();
            let slot = slots.entry(key.clone()).or_default();
            if slot.loading || (!force && slot.value.is_some() && !due(slot.tried, now_secs(), self.0.config.max_age)) {
                return;
            }
            slot.loading = true;
            slot.tried = Some(now_secs());
        }
        self.notify();
        let (this, cancel, repo, fetch) =
            (self.clone(), self.0.cancel.borrow().clone(), repo.to_string(), self.0.config.fetch);
        glib::spawn_future_local(async move {
            let job = gio::spawn_blocking({
                let cancel = cancel.clone();
                move || -> Result<Option<T>, GitHubError> {
                    let client = link.client()?.with_cancel(cancel);
                    fetch(&client, &repo, number)
                }
            });
            let done = job.await;
            this.finish(&cancel, &key, done);
        });
    }

    /// Reads the pull request again when the interval has gone by since the last try. The open one has checks and comments that change.
    pub fn refresh_if_due(&self, repo: &str, number: i64, interval: u32) {
        let tried = self.0.slots.borrow().get(&key(repo, number)).and_then(|slot| slot.tried);
        if due(tried, now_secs(), interval) {
            self.load(repo, number, true);
        }
    }

    fn finish(
        &self,
        cancel: &CancelToken,
        key: &str,
        done: Result<Result<Option<T>, GitHubError>, Box<dyn std::any::Any + Send>>,
    ) {
        // Signed out while it was reading: what came back belongs to nobody.
        if cancel.is_cancelled() {
            return;
        }
        {
            let mut slots = self.0.slots.borrow_mut();
            let slot = slots.entry(key.to_string()).or_default();
            slot.loading = false;
            match done {
                Ok(Ok(Some(value))) => {
                    slot.value = Some(Rc::new(value));
                    slot.error = None;
                    trim(&mut slots, self.0.config.keep, key);
                }
                Ok(Ok(None)) => slot.error = Some((self.0.config.missing)()),
                Ok(Err(GitHubError::Cancelled)) => {}
                // A refused token is useless: the session drops it, and the listener below clears what was read with it.
                Ok(Err(GitHubError::Rejected)) => {
                    drop(slots);
                    return github::session().reject();
                }
                Ok(Err(error)) => slot.error = Some(error.message()),
                Err(_) => slot.error = Some(tr(self.0.config.failed)),
            }
        }
        self.notify();
    }

    fn follow(&self, state: &State) {
        match state {
            State::SignedIn(_) => self.0.signed_in.set(true),
            State::SignedOut(_) => {
                if self.0.signed_in.replace(false) {
                    self.0.cancel.replace(CancelToken::new()).cancel();
                    self.0.slots.borrow_mut().clear();
                    self.notify();
                }
            }
            State::Checking => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots(reads: &[(&str, Option<i64>, bool)]) -> HashMap<String, Slot<u8>> {
        reads
            .iter()
            .map(|(key, tried, loading)| {
                (key.to_string(), Slot { value: Some(Rc::new(0)), error: None, tried: *tried, loading: *loading })
            })
            .collect()
    }

    fn left(slots: &HashMap<String, Slot<u8>>) -> Vec<String> {
        let mut keys: Vec<String> = slots.keys().cloned().collect();
        keys.sort();
        keys
    }

    #[test]
    fn the_oldest_reads_go_first_and_the_new_one_stays() {
        let mut held =
            slots(&[("a", Some(1), false), ("b", Some(2), false), ("c", Some(3), false), ("new", Some(4), false)]);
        trim(&mut held, 2, "new");
        assert_eq!(left(&held), ["c", "new"]);
        trim(&mut held, 2, "new");
        assert_eq!(left(&held), ["c", "new"], "nothing more to drop");
    }

    #[test]
    fn a_read_in_progress_and_a_slot_with_no_value_are_not_dropped() {
        let mut held = slots(&[("busy", Some(1), true), ("old", Some(2), false), ("new", Some(9), false)]);
        held.insert("failed".into(), Slot { value: None, error: Some("x".into()), tried: Some(0), loading: false });
        trim(&mut held, 1, "new");
        assert_eq!(left(&held), ["busy", "failed", "new"]);
    }

    #[test]
    fn no_bound_keeps_everything_and_a_bound_of_zero_keeps_the_one_just_read() {
        let mut held = slots(&[("a", Some(1), false), ("b", Some(2), false)]);
        trim(&mut held, usize::MAX, "b");
        assert_eq!(left(&held), ["a", "b"]);
        trim(&mut held, 0, "b");
        assert_eq!(left(&held), ["b"]);
    }
}

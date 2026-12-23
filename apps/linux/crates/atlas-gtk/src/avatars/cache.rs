//! What the app knows about each picture address, so a long list does not ask twice. A picture Gravatar does not have (404) is
//! remembered for the session, like the macOS store does; a lookup that failed for another reason (no network, a 5xx) is tried
//! again after a while.

use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const RETRY_AFTER: Duration = Duration::from_secs(300);

pub type Done<T> = Box<dyn FnOnce(Option<T>)>;

enum Slot<T> {
    Pending(Vec<Done<T>>),
    Found(T),
    Missing,
    Failed(Instant),
}

pub enum Outcome<T> {
    Found(T),
    Missing,
    Failed,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Lookup<T> {
    Found(T),
    Absent,
    /// A request for this address is already under way: wait for it.
    Wait,
    /// Nobody has asked yet, or the last try failed long enough ago: the caller starts the request.
    Start,
}

pub struct Cache<T> {
    slots: HashMap<String, Slot<T>>,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self { slots: HashMap::new() }
    }
}

impl<T: Clone> Cache<T> {
    pub fn lookup(&self, url: &str, now: Instant) -> Lookup<T> {
        match self.slots.get(url) {
            None => Lookup::Start,
            Some(Slot::Found(value)) => Lookup::Found(value.clone()),
            Some(Slot::Missing) => Lookup::Absent,
            Some(Slot::Pending(_)) => Lookup::Wait,
            Some(Slot::Failed(at)) if now.saturating_duration_since(*at) < RETRY_AFTER => Lookup::Absent,
            Some(Slot::Failed(_)) => Lookup::Start,
        }
    }

    /// The caller is about to request `url`; `done` hears the result.
    pub fn start(&mut self, url: &str, done: Done<T>) {
        self.slots.insert(url.to_string(), Slot::Pending(vec![done]));
    }

    pub fn wait(&mut self, url: &str, done: Done<T>) {
        if let Some(Slot::Pending(waiting)) = self.slots.get_mut(url) {
            waiting.push(done);
        }
    }

    /// The request ended. Those who waited for it are returned, to be called once the cache is no longer borrowed.
    pub fn finish(&mut self, url: &str, outcome: Outcome<T>, now: Instant) -> Vec<Done<T>> {
        let slot = match outcome {
            Outcome::Found(value) => Slot::Found(value),
            Outcome::Missing => Slot::Missing,
            Outcome::Failed => Slot::Failed(now),
        };
        match self.slots.insert(url.to_string(), slot) {
            Some(Slot::Pending(waiting)) => waiting,
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    fn listener(log: &Rc<RefCell<Vec<Option<u8>>>>) -> Done<u8> {
        let log = log.clone();
        Box::new(move |value| log.borrow_mut().push(value))
    }

    #[test]
    fn an_address_nobody_asked_for_is_started_and_those_who_join_are_all_told() {
        let (mut cache, now, log) = (Cache::<u8>::default(), Instant::now(), Rc::default());
        assert_eq!(cache.lookup("a", now), Lookup::Start);
        cache.start("a", listener(&log));
        assert_eq!(cache.lookup("a", now), Lookup::Wait);
        cache.wait("a", listener(&log));
        let waiting = cache.finish("a", Outcome::Found(7), now);
        assert_eq!(waiting.len(), 2);
        for done in waiting {
            done(Some(7));
        }
        assert_eq!(*log.borrow(), vec![Some(7), Some(7)]);
        assert_eq!(cache.lookup("a", now), Lookup::Found(7));
    }

    #[test]
    fn a_picture_that_does_not_exist_is_not_asked_for_again() {
        let (mut cache, now, log) = (Cache::<u8>::default(), Instant::now(), Rc::default());
        cache.start("a", listener(&log));
        cache.finish("a", Outcome::Missing, now);
        assert_eq!(cache.lookup("a", now + Duration::from_secs(86_400)), Lookup::Absent);
    }

    #[test]
    fn a_failed_lookup_is_tried_again_after_five_minutes_and_not_before() {
        let (mut cache, now, log) = (Cache::<u8>::default(), Instant::now(), Rc::default());
        cache.start("a", listener(&log));
        cache.finish("a", Outcome::Failed, now);
        assert_eq!(cache.lookup("a", now + Duration::from_secs(299)), Lookup::Absent);
        assert_eq!(cache.lookup("a", now + Duration::from_secs(300)), Lookup::Start);
    }

    #[test]
    fn a_wait_for_an_address_that_is_not_pending_is_dropped_not_kept() {
        let (mut cache, now, log) = (Cache::<u8>::default(), Instant::now(), Rc::default());
        cache.wait("a", listener(&log));
        assert!(cache.finish("a", Outcome::Missing, now).is_empty());
    }
}

//! What is known about an update, and who is told when it changes. One state for the whole process: the window banner, the Settings row
//! and the actions all read it.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use atlas_github::updates::Update;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Update),
    Downloading(Update),
    /// Downloaded and checked against GitHub's checksum; `command` is what installs it.
    Ready {
        update: Update,
        path: PathBuf,
        command: String,
    },
    SignedOut,
    NoPackage,
    CheckFailed(String),
    DownloadFailed {
        update: Update,
        text: String,
    },
}

type Listener = Rc<dyn Fn(&State)>;

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
    static LISTENERS: RefCell<Vec<(u64, Listener)>> = const { RefCell::new(Vec::new()) };
    static NEXT: Cell<u64> = const { Cell::new(1) };
}

pub fn get() -> State {
    STATE.with(|state| state.borrow().clone())
}

pub fn set(state: State) {
    STATE.with(|current| current.replace(state.clone()));
    let all: Vec<Listener> = LISTENERS.with(|all| all.borrow().iter().map(|(_, listener)| listener.clone()).collect());
    all.iter().for_each(|listener| listener(&state));
}

pub fn connect(listener: impl Fn(&State) + 'static) -> u64 {
    let id = NEXT.with(|next| next.replace(next.get() + 1));
    LISTENERS.with(|all| all.borrow_mut().push((id, Rc::new(listener))));
    id
}

pub fn disconnect(id: u64) {
    LISTENERS.with(|all| all.borrow_mut().retain(|(known, _)| *known != id));
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn listeners_hear_each_change_until_they_are_removed() {
        set(State::Idle);
        let heard = Rc::new(Cell::new(0));
        let id = connect({
            let heard = heard.clone();
            move |state| {
                if *state == State::Checking {
                    heard.set(heard.get() + 1);
                }
            }
        });
        set(State::Checking);
        set(State::Current);
        set(State::Checking);
        assert_eq!((heard.get(), get()), (2, State::Checking));
        disconnect(id);
        set(State::Checking);
        assert_eq!(heard.get(), 2);
        set(State::Idle);
    }

    #[test]
    fn a_listener_may_change_the_state_it_heard_without_a_borrow_error() {
        set(State::Idle);
        let id = connect(|state| {
            if *state == State::Checking {
                set(State::Current);
            }
        });
        set(State::Checking);
        assert_eq!(get(), State::Current);
        disconnect(id);
        set(State::Idle);
    }
}

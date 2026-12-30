//! Whether the app keeps running with no window open. GTK ends the app with its last window unless something holds it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;

use crate::settings;

/// The app is held, apart from its windows, while the setting asks for it, and while it was started without a window and none has
/// opened yet. Once a window has opened, a start without one is an ordinary start again.
pub fn wants_hold(keep_running: bool, started_hidden: bool, window_seen: bool) -> bool {
    keep_running || (started_hidden && !window_seen)
}

pub struct Hold {
    app: adw::Application,
    guard: RefCell<Option<gio::ApplicationHoldGuard>>,
    started_hidden: Cell<bool>,
    window_seen: Cell<bool>,
    first_activation: Cell<bool>,
}

impl Hold {
    pub fn new(app: &adw::Application) -> Rc<Self> {
        Rc::new(Self {
            app: app.clone(),
            guard: RefCell::default(),
            started_hidden: Cell::new(false),
            window_seen: Cell::new(false),
            first_activation: Cell::new(true),
        })
    }

    /// This start was asked to open no window (`--background`).
    pub fn start_hidden(&self) {
        self.started_hidden.set(true);
    }

    /// True once, for the activation that comes with a start without a window: it opens nothing.
    pub fn skip_first_activation(&self) -> bool {
        self.started_hidden.get() && self.first_activation.replace(false)
    }

    /// Follows the setting and the windows from here on.
    pub fn follow(self: &Rc<Self>) {
        let hold = self.clone();
        self.app.connect_window_added(move |_, _| {
            hold.window_seen.set(true);
            hold.sync();
        });
        let hold = self.clone();
        settings::shared().connect_keep_running_notify(move |_| hold.sync());
        self.sync();
    }

    fn sync(&self) {
        let want = wants_hold(settings::shared().keep_running(), self.started_hidden.get(), self.window_seen.get());
        let mut guard = self.guard.borrow_mut();
        match (want, guard.is_some()) {
            (true, false) => *guard = Some(self.app.hold()),
            (false, true) => *guard = None,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::wants_hold;

    #[test]
    fn the_app_is_held_for_the_setting_and_for_a_start_without_a_window_that_no_window_has_followed() {
        // keep_running, started_hidden, window_seen
        assert!(!wants_hold(false, false, false), "an ordinary start ends with its last window");
        assert!(!wants_hold(false, false, true));
        assert!(wants_hold(false, true, false), "a login start waits for someone");
        assert!(!wants_hold(false, true, true), "after a window it is an ordinary start");
        for (hidden, seen) in [(false, false), (false, true), (true, false), (true, true)] {
            assert!(wants_hold(true, hidden, seen), "the setting holds it however it started");
        }
    }
}

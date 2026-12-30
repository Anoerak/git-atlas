//! The banner at the top of each window that says what the updates are doing, from the state they share. The text is plain: it holds
//! a command, which has characters that markup would eat.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use gtk::glib;

use super::state::{self, State};
use super::texts::banner_view;

thread_local! {
    static BANNERS: RefCell<Vec<glib::WeakRef<adw::Banner>>> = const { RefCell::new(Vec::new()) };
    static ANNOUNCE: Cell<bool> = const { Cell::new(false) };
}

fn show(banner: &adw::Banner, state: &State) {
    match banner_view(state, ANNOUNCE.get()) {
        Some(view) => {
            banner.set_title(&view.title);
            match view.button {
                Some((label, action)) => {
                    banner.set_button_label(Some(&label));
                    banner.set_action_name(Some(action));
                }
                None => {
                    banner.set_button_label(None);
                    banner.set_action_name(None);
                }
            }
            banner.set_revealed(true);
        }
        None => banner.set_revealed(false),
    }
}

pub fn banner() -> adw::Banner {
    let banner = adw::Banner::builder().use_markup(false).build();
    show(&banner, &state::get());
    BANNERS.with(|all| {
        let mut all = all.borrow_mut();
        all.retain(|banner| banner.upgrade().is_some());
        all.push(banner.downgrade());
    });
    banner
}

/// Says the check that the person asked for as well, for a few seconds after its result.
pub fn announce(on: bool) {
    ANNOUNCE.set(on);
    refresh(&state::get());
}

pub fn refresh(state: &State) {
    BANNERS
        .with(|all| all.borrow().iter().filter_map(|banner| banner.upgrade()).for_each(|banner| show(&banner, state)));
}

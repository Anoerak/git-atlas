//! The General pane. The tray icon joins it with step 4.5 of L4.

use adw::prelude::*;

use crate::autostart;
use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

fn pictures_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Pictures").build();
    group.add(&switch(
        "Gravatar pictures",
        "Looks up each commit author's picture on Gravatar, using a hash of their email. Initials when off.",
        settings.gravatar(),
        { let s = settings.clone(); move |on| s.set_gravatar(on) },
        persist,
    ));
    group
}

const LOGIN: &str = "Starts Git Atlas without a window when you log in, with a file in ~/.config/autostart.";

// The file is the setting: the switch shows whether it is there and writes or removes it.
fn login_row() -> adw::SwitchRow {
    let folder = autostart::folder();
    let row = adw::SwitchRow::builder().title("Open at login").subtitle(LOGIN).use_markup(false).active(autostart::is_on(&folder)).build();
    row.connect_active_notify(move |row| {
        let on = row.is_active();
        // Putting the switch back after a refusal comes here again, and must change nothing.
        if autostart::is_on(&folder) == on {
            return;
        }
        match autostart::program().and_then(|exe| autostart::set(&folder, &exe, on)) {
            Ok(()) => row.set_subtitle(LOGIN),
            Err(error) => {
                row.set_subtitle(&format!("Not changed: {error}"));
                row.set_active(!on);
            }
        }
    });
    row
}

fn background_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Background").build();
    group.add(&switch(
        "Keep running when the last window closes",
        "Pull requests, notifications and the feed stay current with no window open. Quit with Ctrl+Q.",
        settings.keep_running(),
        { let s = settings.clone(); move |on| s.set_keep_running(on) },
        persist,
    ));
    group.add(&login_row());
    group
}

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&pictures_group(settings, persist));
    page.add(&background_group(settings, persist));
    page
}

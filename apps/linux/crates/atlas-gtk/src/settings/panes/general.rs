//! The General pane. Open at login and the tray icon join it with the background mode of L4.

use adw::prelude::*;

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

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&pictures_group(settings, persist));
    page
}

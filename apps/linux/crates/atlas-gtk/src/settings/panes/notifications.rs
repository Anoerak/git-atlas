//! The Notifications pane: where what needs you is shown. The three places combine as the user likes: the bar widget (the notch), the tray
//! icon and the system's own banners. The notices themselves are in `crate::notices`, the widget's feed in `crate::feed`, the tray in
//! `crate::tray`.

use adw::prelude::*;

use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let group = adw::PreferencesGroup::builder()
        .title("Where it shows")
        .description("Turn on as many as you like. The widget and the tray icon show only while Git Atlas runs: under General it can keep running in the background.")
        .build();
    group.add(&switch(
        "Bar widget",
        "The Git Atlas widget in the bar of Omarchy, Plasma or GNOME: the count of what needs you and the live activities, with a card to act from. What it shows is chosen under Notch.",
        settings.widget(),
        { let s = settings.clone(); move |on| s.set_widget(on) },
        persist,
    ));
    group.add(&switch(
        "Tray icon",
        "An icon in the system tray that turns amber while something needs you. It opens Git Atlas, and its menu goes to the pull requests, the inbox and Settings.",
        settings.tray(),
        { let s = settings.clone(); move |on| s.set_tray(on) },
        persist,
    ));
    group.add(&switch(
        "System notifications",
        "A banner when a merge or rebase stops on a conflict, a review is asked of you, the checks of a pull request of yours fail, or one of yours is merged. None while a Git Atlas window has the focus.",
        settings.notifications(),
        { let s = settings.clone(); move |on| s.set_notifications(on) },
        persist,
    ));
    let page = adw::PreferencesPage::new();
    page.add(&group);
    page
}

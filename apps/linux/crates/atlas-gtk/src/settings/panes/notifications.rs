//! The Notifications pane: where what needs you is shown. The three places combine as the user likes: the bar widget (the notch), the tray
//! icon and the system's own banners. The notices themselves are in `crate::notices`, the widget's feed in `crate::feed`, the tray in
//! `crate::tray`.

use adw::prelude::*;

use crate::i18n::{n_, tr, tr_f};
use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

fn quiet_subtitle() -> String {
    let left = crate::notices::quiet::left_text();
    let rule = tr("No banner and no toast until it ends. The activities that are running stay in the widget.");
    if left.is_empty() { rule } else { tr_f!("{left}. {rule}", left = left, rule = rule) }
}

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Where it shows"))
        .description(tr("Turn on as many as you like. The widget and the tray icon show only while Git Atlas runs: under General it can keep running in the background."))
        .build();
    group.add(&switch(
        n_("Bar widget"),
        n_("The Git Atlas widget in the bar of Omarchy, Plasma or GNOME: the count of what needs you and the live activities, with a card to act from. What it shows is chosen under Notch."),
        settings.widget(),
        { let s = settings.clone(); move |on| s.set_widget(on) },
        persist,
    ));
    group.add(&switch(
        n_("Tray icon"),
        n_("An icon in the system tray that turns amber while something needs you. It opens Git Atlas, and its menu goes to the pull requests, the inbox and Settings."),
        settings.tray(),
        { let s = settings.clone(); move |on| s.set_tray(on) },
        persist,
    ));
    group.add(&switch(
        n_("System notifications"),
        n_("A banner when a merge or rebase stops on a conflict, a review is asked of you, the checks of a pull request of yours fail, or one of yours is merged. None while a Git Atlas window has the focus."),
        settings.notifications(),
        { let s = settings.clone(); move |on| s.set_notifications(on) },
        persist,
    ));
    let quiet = adw::PreferencesGroup::builder().title(tr("Quiet")).build();
    let row = switch(
        n_("Quiet for 1 hour"),
        &quiet_subtitle(),
        crate::notices::quiet::is_quiet(),
        crate::notices::quiet::set,
        persist,
    );
    quiet.add(&row);
    let page = adw::PreferencesPage::new();
    page.add(&group);
    page.add(&quiet);
    page
}

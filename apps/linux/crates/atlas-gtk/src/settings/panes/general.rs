//! The General pane. The tray icon joins it with step 4.5 of L4.

use adw::prelude::*;

use crate::autostart;
use crate::i18n::{n_, tr, tr_f};
use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

fn pictures_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Pictures")).build();
    group.add(&switch(
        n_("Gravatar pictures"),
        n_("Looks up each commit author's picture on Gravatar, using a hash of their email. Initials when off."),
        settings.gravatar(),
        {
            let s = settings.clone();
            move |on| s.set_gravatar(on)
        },
        persist,
    ));
    group
}

const LOGIN: &str = n_("Starts Git Atlas without a window when you log in, with a file in ~/.config/autostart.");

// The file is the setting: the switch shows whether it is there and writes or removes it.
fn login_row() -> adw::SwitchRow {
    let folder = autostart::folder();
    let row = adw::SwitchRow::builder()
        .title(tr("Open at login"))
        .subtitle(tr(LOGIN))
        .use_markup(false)
        .active(autostart::is_on(&folder))
        .build();
    row.connect_active_notify(move |row| {
        let on = row.is_active();
        // Putting the switch back after a refusal comes here again, and must change nothing.
        if autostart::is_on(&folder) == on {
            return;
        }
        match autostart::program().and_then(|exe| autostart::set(&folder, &exe, on)) {
            Ok(()) => row.set_subtitle(&tr(LOGIN)),
            Err(error) => {
                row.set_subtitle(&tr_f!("Not changed: {error}", error = error));
                row.set_active(!on);
            }
        }
    });
    row
}

fn background_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Background")).build();
    group.add(&switch(
        n_("Keep running when the last window closes"),
        n_("Pull requests, notifications and the feed stay current with no window open. Quit with Ctrl+Q."),
        settings.keep_running(),
        {
            let s = settings.clone();
            move |on| s.set_keep_running(on)
        },
        persist,
    ));
    group.add(&login_row());
    group
}

// The flag the app keeps is "was shown"; the switch says the opposite, "show it", so turning it on starts the guide over.
fn guide_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Welcome guide")).build();
    let again = switch(
        n_("Show it at the next start"),
        n_("The short tour of what each part is for. It marks itself as shown the first time it closes."),
        !settings.guide_seen(),
        {
            let s = settings.clone();
            move |on| s.set_guide_seen(!on)
        },
        persist,
    );
    settings.connect_guide_seen_notify({
        let again = again.downgrade();
        move |settings| {
            if let Some(again) = again.upgrade() {
                again.set_active(!settings.guide_seen());
            }
        }
    });
    group.add(&again);
    let now = adw::ActionRow::builder()
        .title(tr("Show it now"))
        .subtitle(tr("Also in the main menu, as Welcome Guide."))
        .use_markup(false)
        .build();
    let button = gtk::Button::builder().label(tr("Show")).valign(gtk::Align::Center).build();
    button.connect_clicked(|button| {
        let _ = button.activate_action("app.welcome", None);
    });
    now.add_suffix(&button);
    now.set_activatable_widget(Some(&button));
    group.add(&now);
    group
}

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&pictures_group(settings, persist));
    page.add(&background_group(settings, persist));
    page.add(&guide_group(settings, persist));
    page
}

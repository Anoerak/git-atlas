//! The General pane. The tray icon joins it with step 4.5 of L4.

use adw::prelude::*;

use crate::autostart;
use crate::i18n::{LANGUAGES, n_, tr, tr_f};
use crate::settings::Settings;
use crate::settings::rows::{Persist, choice, switch};

// The first choice is the language of the system; the others are `LANGUAGES`, in that order.
fn language_index(code: &str) -> u32 {
    LANGUAGES.iter().position(|(known, _)| *known == code).map_or(0, |at| at as u32 + 1)
}

fn language_code(index: u32) -> &'static str {
    index.checked_sub(1).and_then(|at| LANGUAGES.get(at as usize)).map_or("", |(code, _)| code)
}

const LANGUAGE_HINT: &str =
    n_("The window, its dialogs, the tray and the notices. The widgets on the bar follow the language of the desktop.");

// The language is read when the program starts, so a change waits for a restart; the group says so and its row offers it. The hint is
// the group's description, not the row's subtitle: a long subtitle would squeeze the name of the language down to a few letters.
fn language_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Language")).description(tr(LANGUAGE_HINT)).build();
    let mut words = vec![n_("System default")];
    words.extend(LANGUAGES.iter().map(|(_, name)| *name));
    let row = choice(
        n_("Display language"),
        "",
        &words,
        language_index(&settings.language()),
        {
            let s = settings.clone();
            move |index| s.set_language(language_code(index).to_string())
        },
        persist,
    );
    let button = gtk::Button::builder()
        .label(tr("Restart"))
        .valign(gtk::Align::Center)
        .visible(false)
        .action_name("app.restart-now")
        .css_classes(["suggested-action"])
        .build();
    row.add_suffix(&button);
    let started_with = row.selected();
    row.connect_selected_notify({
        let group = group.downgrade();
        move |row| {
            let changed = row.selected() != started_with;
            button.set_visible(changed);
            if let Some(group) = group.upgrade() {
                group.set_description(Some(&if changed {
                    tr("Restart Git Atlas to use the new language.")
                } else {
                    tr(LANGUAGE_HINT)
                }));
            }
        }
    });
    group.add(&row);
    group
}

fn pictures_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Pictures")).build();
    group.add(&switch(
        n_("Author pictures"),
        n_("Gravatar looks up each commit author's picture with a hash of their email. For a GitHub noreply address, GitHub is asked with the account number in it. Off, initials are shown."),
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
    page.add(&language_group(settings, persist));
    page.add(&pictures_group(settings, persist));
    page.add(&background_group(settings, persist));
    page.add(&super::updates_group::group(settings, persist));
    page.add(&guide_group(settings, persist));
    page
}

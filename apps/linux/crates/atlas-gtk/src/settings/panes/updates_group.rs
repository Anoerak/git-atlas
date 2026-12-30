//! The Updates group of the General pane: when to check, whether to include the builds of main, and a row to check now. What it says
//! follows the state of the updates, so a check from the menu shows up here as well.

use adw::prelude::*;

use crate::i18n::{n_, tr};
use crate::settings::Settings;
use crate::settings::rows::{Persist, choice, switch};
use crate::updates::{self, CHECKS};

const HINT: &str = n_(
    "Checks the releases of the Git Atlas repository on GitHub with your account, once a day. Installing stays with you: it needs your password, so Git Atlas shows the command.",
);

pub fn group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr("Updates")).description(tr(HINT)).build();
    let at = CHECKS.iter().position(|known| *known == settings.updates_check()).unwrap_or(0) as u32;
    group.add(&choice(
        n_("Check for updates"),
        "",
        &[n_("Never"), n_("Tell me"), n_("Download them")],
        at,
        {
            let s = settings.clone();
            move |index| s.set_updates_check(CHECKS.get(index as usize).copied().unwrap_or("never").to_string())
        },
        persist,
    ));
    group.add(&switch(
        n_("Include builds from main"),
        n_("Untested builds of the latest main, which come before the releases."),
        settings.updates_edge(),
        {
            let s = settings.clone();
            move |on| s.set_updates_edge(on)
        },
        persist,
    ));
    let now = adw::ActionRow::builder()
        .title(tr("Check for an update"))
        .subtitle(updates::status_text(&updates::state()))
        .use_markup(false)
        .subtitle_lines(3)
        .build();
    let button = gtk::Button::builder()
        .label(tr("Check now"))
        .valign(gtk::Align::Center)
        .action_name("app.check-updates")
        .build();
    now.add_suffix(&button);
    now.set_activatable_widget(Some(&button));
    let id = updates::connect({
        let now = now.downgrade();
        move |state| {
            if let Some(now) = now.upgrade() {
                now.set_subtitle(&updates::status_text(state));
            }
        }
    });
    now.connect_destroy(move |_| updates::disconnect(id));
    group.add(&now);
    group
}

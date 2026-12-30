//! The Appearance pane: the icon of the app and the look of the window, each a list to pick from. Both change at once.

use adw::prelude::*;

use crate::i18n::{n_, tr, tr_f};
use crate::icon_variants;
use crate::looks;
use crate::settings::Settings;
use crate::settings::rows::Persist;

struct Entry {
    id: String,
    name: String,
    about: String,
    picture: Option<gtk::Image>,
}

// One radio row for each entry; the one whose id is `chosen` starts selected, and a click saves the choice.
fn radio_group(
    title: &str,
    description: &str,
    entries: Vec<Entry>,
    chosen: &str,
    set: impl Fn(&str) + Clone + 'static,
    persist: &Persist,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(tr(title)).description(tr(description)).build();
    let leader = gtk::CheckButton::new();
    // An id that is gone (a deleted look) shows the first row selected, which is what the app uses then.
    let selected = entries.iter().position(|entry| entry.id == chosen).unwrap_or(0);
    for (at, entry) in entries.into_iter().enumerate() {
        let check = if at == 0 { leader.clone() } else { gtk::CheckButton::builder().group(&leader).build() };
        check.set_active(at == selected);
        let row = adw::ActionRow::builder()
            .title(tr(&entry.name))
            .subtitle(tr(&entry.about))
            .use_markup(false)
            .activatable_widget(&check)
            .build();
        if let Some(picture) = &entry.picture {
            row.add_prefix(picture);
        }
        row.add_suffix(&check);
        let (id, set, persist) = (entry.id, set.clone(), persist.clone());
        check.connect_toggled(move |check| {
            if check.is_active() {
                set(&id);
                persist();
            }
        });
        group.add(&row);
    }
    group
}

const ICON_PIXELS: i32 = 48;

fn icon_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let entries = icon_variants::ALL
        .iter()
        .map(|variant| {
            let picture = gtk::Image::from_gicon(&icon_variants::preview(variant));
            picture.set_pixel_size(ICON_PIXELS);
            Entry {
                id: variant.id.into(),
                name: variant.name.into(),
                about: variant.about.into(),
                picture: Some(picture),
            }
        })
        .collect();
    let settings_for_set = settings.clone();
    radio_group(
        n_("App icon"),
        n_(
            "For the launcher, the window and the tray. A copy is kept in ~/.local/share/icons; the Omarchy one follows the theme.",
        ),
        entries,
        &settings.app_icon(),
        move |id| settings_for_set.set_app_icon(id),
        persist,
    )
}

// The folder with the home written as ~, as the rest of the text names it.
fn shown(path: &std::path::Path) -> String {
    let home = gtk::glib::home_dir();
    path.strip_prefix(&home).map_or_else(|_| path.display().to_string(), |rest| format!("~/{}", rest.display()))
}

fn look_group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let entries = looks::all()
        .into_iter()
        .map(|look| Entry { id: look.id, name: look.name, about: look.about, picture: None })
        .collect();
    let settings_for_set = settings.clone();
    radio_group(
        n_("Look"),
        &tr_f!(
            "Colours and shapes. Add your own as a folder with a look.css in {folder}.",
            folder = shown(&looks::user::folder())
        ),
        entries,
        &settings.look(),
        move |id| settings_for_set.set_look(id),
        persist,
    )
}

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&look_group(settings, persist));
    page.add(&icon_group(settings, persist));
    page
}

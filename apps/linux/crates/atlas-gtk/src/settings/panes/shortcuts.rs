//! The Shortcuts pane: every key of the app, read only, from the table the cheat sheet uses, so that the two cannot differ.

use adw::prelude::*;

pub fn page() -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder().description("Every key the app has. The same list is on Ctrl+? and in the main menu.").build();
    for (title, items) in crate::shortcuts::table() {
        let group = adw::PreferencesGroup::builder().title(title).build();
        for (name, keys) in items {
            let row = adw::ActionRow::builder().title(name).use_markup(false).focusable(false).build();
            row.add_suffix(&gtk::ShortcutLabel::builder().accelerator(keys.replace('|', " ")).valign(gtk::Align::Center).build());
            group.add(&row);
        }
        page.add(&group);
    }
    page
}

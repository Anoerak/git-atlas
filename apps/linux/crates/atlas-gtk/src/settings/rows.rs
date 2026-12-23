//! The two kinds of row most settings are, a switch and a choice from a list. Each saves the settings after a change.

use std::rc::Rc;

use adw::prelude::*;

pub type Persist = Rc<dyn Fn()>;

pub fn switch(title: &str, subtitle: &str, on: bool, set: impl Fn(bool) + 'static, persist: &Persist) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).subtitle(subtitle).active(on).build();
    let persist = persist.clone();
    row.connect_active_notify(move |row| {
        set(row.is_active());
        persist();
    });
    row
}

pub fn choice(title: &str, subtitle: &str, words: &[&str], selected: u32, set: impl Fn(u32) + 'static, persist: &Persist) -> adw::ComboRow {
    let row = adw::ComboRow::builder().title(title).subtitle(subtitle).model(&gtk::StringList::new(words)).selected(selected).build();
    let persist = persist.clone();
    row.connect_selected_notify(move |row| {
        set(row.selected());
        persist();
    });
    row
}

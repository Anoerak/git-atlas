//! The two kinds of row most settings are, a switch and a choice from a list. Each saves the settings after a change.

use crate::i18n::tr;
use std::rc::Rc;

use adw::prelude::*;

pub type Persist = Rc<dyn Fn()>;

/// `title` and `subtitle` are texts of the catalog (`tools/i18n.sh` reads them from the calls) and are translated here; so are the
/// `words` of `choice`, which a call marks with `n_`.
pub fn switch(
    title: &str,
    subtitle: &str,
    on: bool,
    set: impl Fn(bool) + 'static,
    persist: &Persist,
) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(tr(title)).subtitle(tr(subtitle)).active(on).build();
    let persist = persist.clone();
    row.connect_active_notify(move |row| {
        set(row.is_active());
        persist();
    });
    row
}

pub fn choice(
    title: &str,
    subtitle: &str,
    words: &[&str],
    selected: u32,
    set: impl Fn(u32) + 'static,
    persist: &Persist,
) -> adw::ComboRow {
    let words: Vec<String> = words.iter().map(|word| tr(word)).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let row = adw::ComboRow::builder()
        .title(tr(title))
        .subtitle(tr(subtitle))
        .model(&gtk::StringList::new(&words))
        .selected(selected)
        .build();
    let persist = persist.clone();
    row.connect_selected_notify(move |row| {
        set(row.selected());
        persist();
    });
    row
}

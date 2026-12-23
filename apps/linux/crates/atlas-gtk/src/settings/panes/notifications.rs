//! The Notifications pane: one switch, as in the macOS app. The notices themselves are in `crate::notices`.

use adw::prelude::*;

use crate::settings::Settings;
use crate::settings::rows::{Persist, switch};

pub fn page(settings: &Settings, persist: &Persist) -> adw::PreferencesPage {
    let group = adw::PreferencesGroup::builder().title("Notices").build();
    group.add(&switch(
        "Send notifications",
        "A banner when a merge or rebase stops on a conflict, a review is asked of you, the checks of a pull request of yours fail, or one of yours is merged. None while a Git Atlas window has the focus.",
        settings.notifications(),
        { let s = settings.clone(); move |on| s.set_notifications(on) },
        persist,
    ));
    let page = adw::PreferencesPage::new();
    page.add(&group);
    page
}

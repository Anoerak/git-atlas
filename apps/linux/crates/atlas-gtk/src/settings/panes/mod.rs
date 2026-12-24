//! The panes of the Settings window, one libadwaita page each, in the order of the sidebar. A pane is here when it has rows: the macOS
//! panes with nothing to hold on Linux yet (Repositories) are not drawn empty.

mod accounts;
mod diff;
mod general;
mod git;
mod notch;
mod notifications;
mod shortcuts;

use super::Settings;
use super::rows::Persist;
use crate::icons;

pub struct Pane {
    pub title: &'static str,
    pub icon: &'static str,
    pub page: adw::PreferencesPage,
}

pub fn all(dialog: &adw::Dialog, settings: &Settings, persist: &Persist) -> Vec<Pane> {
    vec![
        Pane { title: "General", icon: "preferences-system-symbolic", page: general::page(settings, persist) },
        Pane { title: "Notch", icon: "video-display-symbolic", page: notch::page(settings, persist) },
        Pane { title: "Notifications", icon: "preferences-system-notifications-symbolic", page: notifications::page(settings, persist) },
        Pane { title: "Git", icon: icons::BRANCH, page: git::page(dialog, settings, persist) },
        Pane { title: "Accounts", icon: "avatar-default-symbolic", page: accounts::page(dialog, settings, persist) },
        Pane { title: "Shortcuts", icon: "input-keyboard-symbolic", page: shortcuts::page() },
    ]
}

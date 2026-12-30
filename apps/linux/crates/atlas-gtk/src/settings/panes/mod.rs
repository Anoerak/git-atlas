//! The panes of the Settings window, one libadwaita page each, in the order of the sidebar. A pane is here when it has rows: the macOS
//! panes with nothing to hold on Linux yet (Repositories) are not drawn empty.

mod accounts;
mod appearance;
mod assistant;
mod diff;
mod general;
mod git;
mod inbox;
mod notch;
mod notch_preview;
mod notch_sample;
mod notifications;
mod shortcuts;
mod updates_group;

use super::Settings;
use super::rows::Persist;
use crate::i18n::n_;
use crate::icons;
use gtk::prelude::*;

pub struct Pane {
    pub title: &'static str,
    pub icon: &'static str,
    pub page: gtk::Widget,
}

pub fn all(dialog: &adw::Dialog, settings: &Settings, persist: &Persist) -> Vec<Pane> {
    vec![
        Pane {
            title: n_("General"),
            icon: "preferences-system-symbolic",
            page: general::page(settings, persist).upcast(),
        },
        Pane {
            title: n_("Appearance"),
            icon: "applications-graphics-symbolic",
            page: appearance::page(settings, persist).upcast(),
        },
        Pane { title: n_("Notch"), icon: "video-display-symbolic", page: notch::page(settings, persist) },
        Pane {
            title: n_("Notifications"),
            icon: "preferences-system-notifications-symbolic",
            page: notifications::page(settings, persist).upcast(),
        },
        Pane { title: "Git", icon: icons::BRANCH, page: git::page(dialog, settings, persist).upcast() },
        Pane {
            title: n_("Accounts"),
            icon: "avatar-default-symbolic",
            page: accounts::page(dialog, settings, persist).upcast(),
        },
        Pane { title: n_("Inbox"), icon: "mail-unread-symbolic", page: inbox::page(settings, persist).upcast() },
        Pane { title: n_("Shortcuts"), icon: "input-keyboard-symbolic", page: shortcuts::page().upcast() },
    ]
}

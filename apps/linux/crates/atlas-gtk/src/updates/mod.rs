//! Updates (item 23): the app checks the releases of its own repository, tells the person when a newer package fits this system, and
//! fetches it when asked, or by itself when Settings says so. It never installs: that needs the password, and a package that was
//! not signed is not run for the person. The checksum GitHub lists for the file is checked, the command to install is shown and can be
//! copied. The check is once a day and off until the person turns it on.

mod banner;
mod running;
mod state;
mod store;
mod texts;
mod work;

use adw::prelude::*;
use gtk::{gdk, gio, glib};

pub use banner::banner;
pub use running::{running, version_line};
pub use state::{State, connect, disconnect, get as state};
pub use texts::status_text;

use crate::i18n::tr;
use crate::{github, settings};

/// What Settings may hold for "Check for updates", in the order of its choices.
pub const CHECKS: [&str; 3] = ["never", "tell", "download"];

pub fn check_known(text: &str) -> bool {
    CHECKS.contains(&text)
}

const DAY_SECONDS: i64 = 24 * 3600;
const TICK_SECONDS: u32 = 3600;
const FIRST_LOOK_SECONDS: u32 = 90;
const ANNOUNCE_SECONDS: u32 = 6;

/// Whether a check is due: a day since the last one, or a clock that went back.
pub fn due(now: i64, checked: i64) -> bool {
    now - checked >= DAY_SECONDS || checked > now
}

pub fn register(app: &adw::Application) {
    let check = gio::ActionEntry::builder("check-updates").activate(|_: &adw::Application, _, _| check(true)).build();
    let fetch = gio::ActionEntry::builder("download-update").activate(|_: &adw::Application, _, _| download()).build();
    let copy = gio::ActionEntry::builder("copy-update-command")
        .activate(|_: &adw::Application, _, _| {
            if let (State::Ready { command, .. }, Some(display)) = (state::get(), gdk::Display::default()) {
                display.clipboard().set_text(&command);
            }
        })
        .build();
    let page = gio::ActionEntry::builder("show-update-page")
        .activate(|_: &adw::Application, _, _| match state::get() {
            State::Available(update)
            | State::Downloading(update)
            | State::Ready { update, .. }
            | State::DownloadFailed { update, .. }
                if update.page.starts_with("https://") =>
            {
                github::open_uri(&update.page)
            }
            _ => {}
        })
        .build();
    app.add_action_entries([check, fetch, copy, page]);
}

/// Registers the actions, lets the banners follow the state, and checks once a while after the start and then by the hour, when the
/// setting asks for it and the last check is a day old.
pub fn start(app: &adw::Application) {
    register(app);
    state::connect(banner::refresh);
    glib::timeout_add_seconds_local_once(FIRST_LOOK_SECONDS, tick);
    glib::timeout_add_seconds_local(TICK_SECONDS, || {
        tick();
        glib::ControlFlow::Continue
    });
}

fn tick() {
    if settings::shared().updates_check() != "never" && due(crate::poll::now_secs(), store::read_checked(&store::dir()))
    {
        check(false);
    }
}

// The check that was asked for says its result for a few seconds; one that runs by itself says nothing unless there is an update.
fn settle() {
    glib::timeout_add_seconds_local_once(ANNOUNCE_SECONDS, || banner::announce(false));
}

pub fn check(asked: bool) {
    if matches!(state::get(), State::Checking | State::Downloading(_)) {
        return;
    }
    if asked {
        banner::announce(true);
    }
    let Some(link) = github::session().link() else {
        if asked {
            state::set(State::SignedOut);
            settle();
        }
        return;
    };
    let Some(platform) = running::platform() else {
        if asked {
            state::set(State::NoPackage);
            settle();
        }
        return;
    };
    state::set(State::Checking);
    let (now_running, edge) = (running::running(), settings::shared().updates_edge());
    glib::spawn_future_local(async move {
        let found = gio::spawn_blocking(move || work::check(&link, &platform, &now_running, edge, &store::dir())).await;
        match found {
            Ok(Ok(Some(update))) => {
                state::set(State::Available(update));
                if settings::shared().updates_check() == "download" {
                    download();
                }
            }
            Ok(Ok(None)) => state::set(State::Current),
            Ok(Err(error)) => state::set(State::CheckFailed(error.message())),
            Err(_) => state::set(State::CheckFailed(tr("The check stopped before it was done."))),
        }
        if asked {
            settle();
        }
    });
}

pub fn download() {
    let (State::Available(update) | State::DownloadFailed { update, .. }) = state::get() else {
        return;
    };
    let (Some(link), Some(platform)) = (github::session().link(), running::platform()) else {
        state::set(State::DownloadFailed { update, text: tr("Sign in again to download it.") });
        return;
    };
    state::set(State::Downloading(update.clone()));
    glib::spawn_future_local(async move {
        let job = gio::spawn_blocking({
            let update = update.clone();
            move || work::download(&link, &update, &store::dir())
        });
        match job.await {
            Ok(Ok(path)) => {
                let command =
                    atlas_github::updates::install_command(&platform, &path.to_string_lossy(), running::image_based());
                state::set(State::Ready { update, path, command });
            }
            Ok(Err(text)) => state::set(State::DownloadFailed { update, text }),
            Err(_) => {
                state::set(State::DownloadFailed { update, text: tr("The download stopped before it was done.") })
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_due_after_a_day_or_when_the_clock_went_back() {
        let now = 1_790_000_000;
        assert!(due(now, 0));
        assert!(due(now, now - DAY_SECONDS));
        assert!(!due(now, now - DAY_SECONDS + 1));
        assert!(!due(now, now));
        assert!(due(now, now + 5), "a time in the future cannot be trusted");
    }

    #[test]
    fn the_choices_are_the_three_words_of_the_file() {
        assert_eq!(CHECKS, ["never", "tell", "download"]);
        assert!(check_known("tell") && !check_known("always") && !check_known(""));
    }
}

//! "Quiet for 1 hour": the choice is in the settings as the moment it ends, so it survives a restart and is the same in every window.

use atlas_github::quiet;
use gtk::glib;

use crate::i18n::tr_nf;
use crate::settings;

fn now() -> i64 {
    glib::real_time() / 1_000_000
}

pub fn is_quiet() -> bool {
    quiet::is_quiet(settings::shared().quiet_until(), now())
}

/// Starts a quiet of an hour, or ends the one that is on.
pub fn toggle() {
    set(!is_quiet());
}

pub fn set(on: bool) {
    let settings = settings::shared();
    settings.set_quiet_until(if on { quiet::start(now()) } else { 0 });
    if let Err(message) = settings.save() {
        eprintln!("git-atlas: could not save the settings: {message}");
    }
}

/// What is left of it, for a row that says so; empty when it is not on.
pub fn left_text() -> String {
    left_words(quiet::minutes_left(settings::shared().quiet_until(), now()))
}

fn left_words(minutes: i64) -> String {
    if minutes <= 0 {
        String::new()
    } else {
        tr_nf!("About {count} minute left", "About {count} minutes left", minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::left_words;

    #[test]
    fn the_time_left_is_said_in_minutes_and_not_at_all_when_it_is_over() {
        assert_eq!(left_words(0), "");
        assert_eq!(left_words(1), "About 1 minute left");
        assert_eq!(left_words(10), "About 10 minutes left");
    }
}

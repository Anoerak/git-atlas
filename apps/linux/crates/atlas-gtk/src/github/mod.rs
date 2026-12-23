mod dialog;
mod secret;
mod session;
mod transport;

use gtk::gio;

pub use dialog::{AccountPage, present as present_account};
pub use session::{Link, Source, State, shared as session};

/// Opens a link in the user's browser. Only https links are followed.
pub fn open_uri(uri: &str) {
    if !uri.starts_with("https://") {
        return;
    }
    // A debug build can write the links to a file instead, so that a test can see what would have opened without starting a browser.
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("GIT_ATLAS_OPEN_LOG") {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(file, "{uri}");
        }
        return;
    }
    if let Err(error) = gio::AppInfo::launch_default_for_uri(uri, None::<&gio::AppLaunchContext>) {
        eprintln!("git-atlas: could not open the browser: {}", error.message());
    }
}

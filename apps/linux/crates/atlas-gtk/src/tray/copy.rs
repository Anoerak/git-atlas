//! Text for the clipboard, from the tray menu. A click there is not input to one of our windows, and a compositor may refuse the
//! toolkit's clipboard for that; `wl-copy` is made for it. Without it the clipboard of a window is tried.

use adw::prelude::*;
use gtk::gio;

/// The longest text it takes: a link or a reference, never a document.
const MAX: usize = 4000;

pub fn text(app: &adw::Application, text: &str) {
    if text.is_empty() || text.len() > MAX {
        return;
    }
    // A debug build can write what it would copy to the same file as the links, so that a test touches no clipboard.
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("GIT_ATLAS_OPEN_LOG") {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(file, "copy {text}");
        }
        return;
    }
    let flags =
        gio::SubprocessFlags::STDIN_PIPE | gio::SubprocessFlags::STDOUT_SILENCE | gio::SubprocessFlags::STDERR_SILENCE;
    match gio::Subprocess::newv(&["wl-copy".as_ref()], flags) {
        // The text goes in on its standard input: no word of it is ever an argument.
        Ok(process) => process.communicate_utf8_async(Some(text.to_string()), gio::Cancellable::NONE, |_| {}),
        Err(_) => window_clipboard(app, text),
    }
}

fn window_clipboard(app: &adw::Application, text: &str) {
    match app.active_window().or_else(|| app.windows().into_iter().next()) {
        Some(window) => window.clipboard().set_text(text),
        None => eprintln!("git-atlas: nothing to copy with: wl-copy is not installed and no window is open"),
    }
}

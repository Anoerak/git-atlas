//! What a click on a notice, or on one of its buttons, does in the running app.

use std::path::Path;

use adw::prelude::*;
use atlas_github::notice_plan::Target;
use gtk::gio;

use crate::github;
use crate::open::{self, Ctx, new_window};

pub fn go(ctx: &Ctx, target: &Target) {
    match target {
        Target::Changes(path) => show_repository(ctx, path, "go-changes"),
        Target::Graph(path) => show_repository(ctx, path, "go-graph"),
        Target::Editor(path) => editor(path),
        Target::Pull(url) => show_pull(ctx, url),
        Target::Web(url) => github::open_uri(url),
    }
}

// The window that holds the repository, a new one when it was closed since, then the page.
fn show_repository(ctx: &Ctx, path: &str, action: &str) {
    let path = Path::new(path);
    if !path.is_absolute() {
        return;
    }
    let key = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    open::open(ctx, &key, None);
    if let Some(ui) = ctx.registry.find(&key) {
        ui.window.present();
        gio::prelude::ActionGroupExt::activate_action(&ui.window, action, None);
    }
}

/// Any window will do: the pull requests, the inbox and the repositories are pages of each. With none open (the app is running in
/// the background) one is made, and it asks for a repository.
pub fn any_window(ctx: &Ctx) -> adw::ApplicationWindow {
    let open_window = ctx
        .app
        .active_window()
        .or_else(|| ctx.app.windows().into_iter().next())
        .and_then(|window| window.downcast::<adw::ApplicationWindow>().ok());
    open_window.unwrap_or_else(|| {
        let ui = new_window(ctx);
        ui.empty();
        ui.window.clone()
    })
}

fn show_pull(ctx: &Ctx, url: &str) {
    let window = any_window(ctx);
    window.present();
    gio::prelude::ActionGroupExt::activate_action(&window, "show-pull", Some(&url.to_variant()));
}

fn editor(path: &str) {
    if !Path::new(path).is_absolute() {
        return;
    }
    // A debug build can write what it would start to the same file as the links, so that a test starts no editor.
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("GIT_ATLAS_OPEN_LOG") {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(file, "code {path}");
        }
        return;
    }
    if let Err(error) = gio::Subprocess::newv(&["code".as_ref(), path.as_ref()], gio::SubprocessFlags::NONE) {
        eprintln!("git-atlas: could not start the editor: {}", error.message());
    }
}

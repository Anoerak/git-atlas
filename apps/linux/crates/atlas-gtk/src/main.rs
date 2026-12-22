mod page;
mod window;

use std::path::PathBuf;

use adw::prelude::*;

const APP_ID: &str = "dev.gitatlas.GitAtlas";

fn main() -> gtk::glib::ExitCode {
    // The folder to open: the first argument, else the current folder when it is a repository root.
    let repo = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok().filter(|dir| dir.join(".git").exists()));
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| window::build(app, repo.clone()));
    // GApplication would read the folder argument as a file to open, so it gets only the program name.
    app.run_with_args(&["git-atlas"])
}

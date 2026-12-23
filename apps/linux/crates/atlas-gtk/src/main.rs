mod age;
mod avatars;
mod changes;
mod commit_box;
mod details;
mod diff;
mod graph;
mod icons;
mod live;
mod open;
mod pane;
mod registry;
mod settings;
mod sidebar;
mod splice;
mod status_line;
mod style;
mod theme;
mod window;

use adw::prelude::*;
use gtk::gio;

use crate::open::{Ctx, new_window, open};
use crate::registry::Registry;
use crate::theme::Theme;

const APP_ID: &str = "dev.gitatlas.GitAtlas";

fn activate(ctx: &Ctx) {
    // A second start without a folder only brings a window forward.
    if let Some(window) = ctx.app.active_window().or_else(|| ctx.app.windows().into_iter().next()) {
        window.present();
        return;
    }
    // The first start: the current folder when it is a repository root, else a window that asks for one.
    match std::env::current_dir().ok().filter(|dir| dir.join(".git").exists()) {
        Some(dir) => open(ctx, &dir, None),
        None => {
            let ui = new_window(ctx);
            ui.empty();
            ui.window.present();
        }
    }
}

fn main() -> gtk::glib::ExitCode {
    // HANDLES_OPEN makes GApplication carry the folders of a second start over to the running process.
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
    let ctx = Ctx { app: app.clone(), registry: Registry::default() };
    let theme = std::rc::Rc::new(Theme::default());
    app.connect_startup(move |app| {
        icons::register();
        style::load();
        theme.start();
        let settings = gio::ActionEntry::builder("settings")
            .activate(|app: &adw::Application, _, _| {
                if let Some(window) = app.active_window() {
                    settings::present(&window);
                }
            })
            .build();
        app.add_action_entries([settings]);
        app.set_accels_for_action("app.settings", &["<Primary>comma"]);
    });
    app.connect_activate({
        let ctx = ctx.clone();
        move |_| activate(&ctx)
    });
    app.connect_open(move |_, files, _| {
        for path in files.iter().filter_map(|file| file.path()) {
            open(&ctx, &path, None);
        }
    });
    app.run()
}

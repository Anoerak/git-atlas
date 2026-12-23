mod age;
mod avatars;
mod changes;
mod commit_box;
mod conversation;
mod cursor;
mod details;
mod diff;
mod feed;
mod github;
mod graph;
mod icons;
mod inbox;
mod live;
mod lock;
mod open;
mod pane;
mod panels;
mod poll;
mod pull_cache;
mod pull_detail;
mod pulls;
mod registry;
mod session;
mod settings;
mod shortcuts;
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
use crate::session::Session;
use crate::theme::Theme;

const APP_ID: &str = "dev.gitatlas.GitAtlas";

fn activate(ctx: &Ctx) {
    // A second start without a folder only brings a window forward.
    if let Some(window) = ctx.app.active_window().or_else(|| ctx.app.windows().into_iter().next()) {
        window.present();
        return;
    }
    // The first start: the repositories that were open, then the current folder when it is a repository root; with neither, a window
    // that asks for one. A folder given on the command line goes through `open` instead, and restores nothing.
    let mut opened = 0;
    for path in ctx.session.saved() {
        open(ctx, &path, None);
        opened += 1;
    }
    if let Some(dir) = std::env::current_dir().ok().filter(|dir| dir.join(".git").exists()) {
        open(ctx, &dir, None);
        opened += 1;
    }
    if opened == 0 {
        let ui = new_window(ctx);
        ui.empty();
        ui.window.present();
    }
}

fn main() -> gtk::glib::ExitCode {
    // HANDLES_OPEN makes GApplication carry the folders of a second start over to the running process.
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
    let ctx = Ctx { app: app.clone(), registry: Registry::default(), session: std::rc::Rc::new(Session::new()) };
    let theme = std::rc::Rc::new(Theme::default());
    app.connect_startup({
        let ctx = ctx.clone();
        move |app| {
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
            let cheat_sheet = gio::ActionEntry::builder("shortcuts")
                .activate(|app: &adw::Application, _, _| {
                    if let Some(window) = app.active_window() {
                        shortcuts::present(&window);
                    }
                })
                .build();
            let account = gio::ActionEntry::builder("github-account")
                .activate(|app: &adw::Application, _, _| {
                    if let Some(window) = app.active_window() {
                        github::present_account(&window);
                    }
                })
                .build();
            let quit = gio::ActionEntry::builder("quit")
                .activate({
                    let ctx = ctx.clone();
                    move |_: &adw::Application, _, _| ctx.session.quit(&ctx.app)
                })
                .build();
            app.add_action_entries([settings, cheat_sheet, account, quit]);
            // "Authorize Token for SSO…" is in the main menu only while the token needs it.
            let authorize = gio::SimpleAction::new("authorize-sso", None);
            authorize.set_enabled(false);
            authorize.connect_activate(|_, _| {
                if let Some(url) = github::session().sso_url() {
                    github::open_uri(&url);
                }
            });
            app.add_action(&authorize);
            github::session().connect(move |_| authorize.set_enabled(github::session().needs_sso()));
            // The model follows the account from here on; then the token an earlier sign-in kept is picked up.
            pulls::start(&ctx);
            inbox::start();
            feed::start(app);
            github::session().restore();
            shortcuts::register(app);
        }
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

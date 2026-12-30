// gitatlas-canary-12450b9a-0d6b-4eee-8a69-afe1170240b0 (CANARY.md at the root)
mod about;
mod activities;
mod age;
mod autostart;
mod avatars;
mod background;
mod bug_report;
mod changes;
mod commit_box;
mod commit_line;
mod compare;
mod conversation;
mod cursor;
mod details;
mod diff;
mod feed;
mod github;
mod graph;
mod hover;
mod i18n;
mod icon_variants;
mod icons;
mod inbox;
mod links;
mod live;
mod lock;
mod looks;
mod menu;
mod notices;
mod open;
mod pane;
mod panels;
mod pick;
mod poll;
mod prompts;
mod pull_cache;
mod pull_detail;
mod pulls;
mod ref_prompts;
mod registry;
mod remote_bar;
mod restart;
mod search;
mod session;
mod settings;
mod shell_actions;
mod shortcuts;
mod sidebar;
mod signals;
mod splice;
mod status_line;
mod style;
mod theme;
mod tray;
mod updates;
mod welcome;
mod window;

use std::ops::ControlFlow;

use adw::prelude::*;
use gtk::gio;
use gtk::glib::{self, ExitCode};

use crate::background::Hold;
use crate::i18n::tr;
use crate::open::{Ctx, canonical, new_window, open};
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
    // The first start: the windows that were open with their repositories, then the current folder when it is a repository root; with
    // neither, a window that asks for one. A folder given on the command line goes through `open` instead, and restores nothing.
    let mut opened = 0;
    for group in ctx.session.saved() {
        let ui = new_window(ctx);
        for path in &group.paths {
            open(ctx, path, Some(ui.clone()));
            opened += 1;
        }
        // The one that was shown, else the first: opening each of them showed it in turn.
        if let Some(shown) = group.selected.as_ref().or(group.paths.first()) {
            ui.select(&canonical(shown));
        }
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
    i18n::init();
    // HANDLES_OPEN makes GApplication carry the folders of a second start over to the running process.
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
    let ctx = Ctx { app: app.clone(), registry: Registry::default(), session: std::rc::Rc::new(Session::new()) };
    let theme = std::rc::Rc::new(Theme::default());
    // A start from the login entry opens no window and keeps the app running until it is quit or a window has come and gone.
    let hold = Hold::new(&app);
    app.add_main_option(
        "background",
        glib::Char::from(0u8),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        &tr("Start without a window and keep running"),
        None,
    );
    app.add_main_option(
        "version",
        glib::Char::from(0u8),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        &tr("Print the version and exit"),
        None,
    );
    app.connect_handle_local_options({
        let hold = hold.clone();
        move |app, options| {
            if options.contains("version") {
                println!("{}", updates::version_line(&updates::running()));
                return ControlFlow::Break(ExitCode::SUCCESS);
            }
            if !options.contains("background") {
                return ControlFlow::Continue(());
            }
            // Registering runs the startup of the first instance, which reads this, so it is said first.
            hold.start_hidden();
            // Started at login while the app already runs: there is nothing to start.
            if app.register(gio::Cancellable::NONE).is_ok() && app.is_remote() {
                return ControlFlow::Break(ExitCode::SUCCESS);
            }
            ControlFlow::Continue(())
        }
    });
    app.connect_startup({
        let (ctx, hold) = (ctx.clone(), hold.clone());
        move |app| {
            icons::register();
            style::load();
            theme.start();
            looks::start();
            icon_variants::start();
            // The words of the app name the host that is signed in.
            let prefs = settings::shared();
            atlas_github::hosts::set_service(&prefs.github_host());
            prefs.connect_github_host_notify(|prefs| atlas_github::hosts::set_service(&prefs.github_host()));
            let settings = gio::ActionEntry::builder("settings")
                .activate(|app: &adw::Application, _, _| {
                    if let Some(window) = app.active_window() {
                        settings::present(&window);
                    }
                })
                .build();
            let guide = gio::ActionEntry::builder("welcome")
                .activate(|app: &adw::Application, _, _| {
                    if let Some(window) = app.active_window() {
                        welcome::present(&window, false);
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
            let about = gio::ActionEntry::builder("about")
                .activate(|app: &adw::Application, _, _| {
                    if let Some(window) = app.active_window() {
                        about::present(&window);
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
            let new_window_action = gio::ActionEntry::builder("new-window")
                .activate({
                    let ctx = ctx.clone();
                    move |_: &adw::Application, _, _| new_window(&ctx).window.present()
                })
                .build();
            let quit = gio::ActionEntry::builder("quit")
                .activate({
                    let ctx = ctx.clone();
                    move |_: &adw::Application, _, _| ctx.session.quit(&ctx.app)
                })
                .build();
            app.add_action_entries([settings, guide, cheat_sheet, about, account, new_window_action, quit]);
            shell_actions::register(&ctx);
            restart::register(&ctx);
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
            notices::start(&ctx);
            inbox::start();
            activities::start();
            feed::start(app);
            tray::start(app);
            restart::watch(&ctx);
            updates::start(app);
            bug_report::register(app);
            github::session().restore();
            shortcuts::register(app);
            hold.follow();
            let quitter = ctx.clone();
            if let Err(error) = signals::quit_on_signal(move || quitter.session.quit(&quitter.app)) {
                eprintln!("git-atlas: SIGTERM and SIGINT are not turned into Quit: {error}");
            }
        }
    });
    app.connect_activate({
        let ctx = ctx.clone();
        move |_| {
            if !hold.skip_first_activation() {
                activate(&ctx);
            }
        }
    });
    // Folders, and the gitatlas:// links that a widget or the desktop hands over (the launcher entry takes the scheme).
    app.connect_open(move |_, files, _| {
        for file in files {
            if file.uri_scheme().is_some_and(|scheme| scheme.eq_ignore_ascii_case("gitatlas")) {
                links::handle(&ctx, &file.uri());
            } else if let Some(path) = file.path() {
                open(&ctx, &path, None);
            }
        }
    });
    app.run()
}

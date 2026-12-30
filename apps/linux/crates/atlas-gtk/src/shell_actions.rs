//! The actions the shell widget calls through `gapplication action`: stage, unstage and commit in an open repository, continue or abort
//! a stopped operation, an inbox thread done or muted, Settings and a window that asks for a folder. The values come as GVariants, so a
//! quote, a newline or a `%` in a message or a file name is data and never part of a command.

use adw::prelude::*;
use gtk::{gio, glib};

use crate::open::{Ctx, new_window};
use crate::{inbox, live, settings};

fn said(result: Result<(), &'static str>) {
    if let Err(why) = result {
        eprintln!("git-atlas: the shell asked for something that was refused: {why}");
    }
}

// Any window will do; with none open (the app is running in the background) one is made.
fn some_window(ctx: &Ctx) -> adw::ApplicationWindow {
    let open = ctx
        .app
        .active_window()
        .or_else(|| ctx.app.windows().into_iter().next())
        .and_then(|window| window.downcast::<adw::ApplicationWindow>().ok());
    open.unwrap_or_else(|| {
        let ui = new_window(ctx);
        ui.empty();
        ui.window.clone()
    })
}

pub fn register(ctx: &Ctx) {
    let stage = gio::ActionEntry::builder("repo-stage")
        .parameter_type(Some(glib::VariantTy::new("(ssb)").expect("a tuple type")))
        .activate(|_: &adw::Application, _, parameter| {
            if let Some((root, file, stage)) = parameter.and_then(|value| value.get::<(String, String, bool)>()) {
                said(live::stage_for(&root, &file, stage));
            }
        })
        .build();
    let commit = gio::ActionEntry::builder("repo-commit")
        .parameter_type(Some(glib::VariantTy::new("(ssb)").expect("a tuple type")))
        .activate(|_: &adw::Application, _, parameter| {
            if let Some((root, message, amend)) = parameter.and_then(|value| value.get::<(String, String, bool)>()) {
                said(live::commit_for(&root, message, amend));
            }
        })
        .build();
    let operation = |name: &'static str, abort: bool| {
        gio::ActionEntry::builder(name)
            .parameter_type(Some(glib::VariantTy::STRING))
            .activate(move |_: &adw::Application, _, parameter| {
                if let Some(root) = parameter.and_then(|value| value.get::<String>()) {
                    said(live::operation_for(&root, abort));
                }
            })
            .build()
    };
    let thread = gio::ActionEntry::builder("thread-done")
        .parameter_type(Some(glib::VariantTy::new("(sb)").expect("a tuple type")))
        .activate(|_: &adw::Application, _, parameter| {
            if let Some((id, mute)) = parameter.and_then(|value| value.get::<(String, bool)>())
                && !id.is_empty()
            {
                inbox::shared().done(&[id], mute);
            }
        })
        .build();
    let open_settings = gio::ActionEntry::builder("open-settings")
        .activate({
            let ctx = ctx.clone();
            move |_: &adw::Application, _, _| {
                let window = some_window(&ctx);
                window.present();
                settings::present(&window);
            }
        })
        .build();
    let quiet_hour = gio::ActionEntry::builder("quiet-hour")
        .activate(|_: &adw::Application, _, _| crate::notices::quiet::toggle())
        .build();
    let open_repository = gio::ActionEntry::builder("open-repository")
        .activate({
            let ctx = ctx.clone();
            move |_: &adw::Application, _, _| some_window(&ctx).present()
        })
        .build();
    let page = |name: &'static str, window_action: &'static str| {
        let ctx = ctx.clone();
        gio::ActionEntry::builder(name)
            .activate(move |_: &adw::Application, _, _| {
                let window = some_window(&ctx);
                window.present();
                gio::prelude::ActionGroupExt::activate_action(&window, window_action, None);
            })
            .build()
    };
    ctx.app.add_action_entries([
        stage,
        commit,
        operation("continue-operation", false),
        operation("abort-operation", true),
        thread,
        open_settings,
        quiet_hour,
        open_repository,
        page("open-pulls", "go-needs-you"),
        page("open-inbox", "go-inbox"),
    ]);
}

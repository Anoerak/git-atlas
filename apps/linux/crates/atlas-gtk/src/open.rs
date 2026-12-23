use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::{CancelToken, Failure, Git, GitError, GraphFilter, Snapshot, read_snapshot};
use gtk::{gio, glib};

use crate::live;
use crate::registry::Registry;
use crate::session::Session;
use crate::window::Ui;

#[derive(Clone)]
pub struct Ctx {
    pub app: adw::Application,
    pub registry: Registry,
    pub session: Rc<Session>,
}

type Loaded = Result<(PathBuf, Snapshot), GitError>;

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned())
}

pub fn new_window(ctx: &Ctx) -> Ui {
    let ctx = ctx.clone();
    Ui::new(&ctx.clone(), move |ui| choose(&ctx, ui))
}

fn choose(ctx: &Ctx, ui: &Ui) {
    let dialog = gtk::FileDialog::builder().title("Open a repository").build();
    let (ctx, ui) = (ctx.clone(), ui.clone());
    dialog.clone().select_folder(Some(&ui.window.clone()), gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|file| file.path()) {
            // A window that shows a repository keeps it: the chosen one opens in a window of its own.
            let into = (!ctx.registry.holds(&ui.window)).then(|| ui.clone());
            open(&ctx, &path, into);
        }
    });
}

// Off the UI thread. The window's token stops git when the window is closed.
fn load(start: &Path, cancel: &CancelToken, filter: &GraphFilter, limit: usize) -> Loaded {
    let root = Git::new(start).with_cancel(cancel.clone()).toplevel()?;
    let snapshot = read_snapshot(&Git::new(&root).with_cancel(cancel.clone()), filter, limit)?;
    Ok((root, snapshot))
}

/// Shows the repository at `path`: in the window already showing it, else in `into` (an empty window), else in a new one.
pub fn open(ctx: &Ctx, path: &Path, into: Option<Ui>) {
    let key = canonical(path);
    if let Some(window) = ctx.registry.find(&key) {
        window.present();
        return;
    }
    let created = into.is_none();
    let ui = into.unwrap_or_else(|| new_window(ctx));
    ctx.registry.set(&ui.window, key.clone());
    ctx.session.remember(&key);
    ui.reading(&name_of(&key));
    let cancel = CancelToken::new();
    ui.window.connect_close_request({
        let (ctx, cancel) = (ctx.clone(), cancel.clone());
        move |window| {
            cancel.cancel();
            ctx.session.closing(&ctx.registry, window);
            // A closed window is not a window that shows the repository: with the app kept running, the next open must make a new one.
            ctx.registry.clear(window);
            glib::Propagation::Proceed
        }
    });
    ui.window.present();

    // The hold keeps the process alive until the stopped git run has been cleaned up, if the last window was just closed.
    let hold = ctx.app.hold();
    let ctx = ctx.clone();
    // The settings are read here, on the UI thread: they are not Send.
    let (filter, limit) = {
        let settings = crate::settings::shared();
        (settings.graph_filter(), settings.page_size() as usize)
    };
    glib::spawn_future_local(async move {
        let job = gio::spawn_blocking({
            let (key, cancel) = (key.clone(), cancel.clone());
            move || load(&key, &cancel, &filter, limit)
        });
        finish(&ctx, &ui, created, &key, &cancel, job.await);
        drop(hold);
    });
}

fn finish(ctx: &Ctx, ui: &Ui, created: bool, key: &Path, cancel: &CancelToken, result: Result<Loaded, Box<dyn std::any::Any + Send>>) {
    match result {
        Ok(Ok((root, snapshot))) => {
            let root = canonical(&root);
            if root != key {
                // The folder was inside a repository that has a window already.
                if let Some(other) = ctx.registry.find(&root).filter(|other| other != &ui.window) {
                    ctx.registry.clear(&ui.window);
                    ctx.session.forget(key);
                    if created {
                        ui.window.close();
                    } else {
                        ui.empty();
                    }
                    other.present();
                    return;
                }
                ctx.registry.set(&ui.window, root.clone());
                ctx.session.forget(key);
                ctx.session.remember(&root);
            }
            ui.show(&name_of(&root), &snapshot, None);
            live::start(ui, name_of(&root), root, cancel.clone(), snapshot);
        }
        Ok(Err(error)) if error.failure == Failure::Cancelled => {}
        Ok(Err(error)) => {
            ctx.registry.clear(&ui.window);
            ctx.session.forget(key);
            ui.fail(&name_of(key), &error.message());
        }
        Err(_) => {
            ctx.registry.clear(&ui.window);
            ctx.session.forget(key);
            ui.fail(&name_of(key), "The read stopped unexpectedly.");
        }
    }
}

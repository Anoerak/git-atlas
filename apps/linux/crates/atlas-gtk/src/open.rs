use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::{CancelToken, Failure, Git, GitError, GraphFilter, Snapshot, read_snapshot};
use gtk::{gio, glib};

use crate::i18n::{tr, tr_f};
use crate::live;
use crate::registry::Registry;
use crate::session::Session;
use crate::window::{RepoView, Ui, name_of};

#[derive(Clone)]
pub struct Ctx {
    pub app: adw::Application,
    pub registry: Registry,
    pub session: Rc<Session>,
}

type Loaded = Result<(PathBuf, Snapshot), GitError>;

/// The folder as the registry keys it: symbolic links followed.
pub fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

pub fn new_window(ctx: &Ctx) -> Ui {
    let ui = Ui::new(ctx);
    // Every way in comes through here (the launcher, a folder on the command line, a link), so the first start of any kind shows it.
    crate::welcome::first_run(&ui.window);
    ui
}

/// Asks for a folder and opens it in `ui`, the window the question came from.
pub fn choose(ctx: &Ctx, ui: &Ui) {
    let dialog = gtk::FileDialog::builder().title(tr("Open a repository")).build();
    let (ctx, ui) = (ctx.clone(), ui.clone());
    dialog.clone().select_folder(Some(&ui.window.clone()), gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|file| file.path()) {
            open(&ctx, &path, Some(ui));
        }
    });
}

/// Asks for a folder that holds repositories (three levels down are searched), opens each one found in `ui` and says how many were new.
pub fn scan(ctx: &Ctx, ui: &Ui) {
    let dialog =
        gtk::FileDialog::builder().title(tr("Scan a folder for repositories")).accept_label(tr("Scan")).build();
    let (ctx, ui) = (ctx.clone(), ui.clone());
    dialog.clone().select_folder(Some(&ui.window.clone()), gio::Cancellable::NONE, move |result| {
        let Some(folder) = result.ok().and_then(|file| file.path()) else { return };
        glib::spawn_future_local(async move {
            let there = folder.clone();
            let found = gio::spawn_blocking(move || {
                atlas_core::find_repositories::find_repositories(&there, atlas_core::find_repositories::SCAN_DEPTH)
            })
            .await
            .unwrap_or_default();
            let name = folder
                .file_name()
                .map_or_else(|| folder.display().to_string(), |name| name.to_string_lossy().into_owned());
            if found.is_empty() {
                return ui.toast(&tr_f!("No repository found under {name}.", name = name));
            }
            let fresh = found.iter().filter(|path| ctx.registry.find(&canonical(path)).is_none()).count();
            for path in &found {
                open(&ctx, path, Some(ui.clone()));
            }
            // The first one found is the one shown: each open shows the repository it opens.
            ui.select(&canonical(&found[0]));
            ui.toast(&tr_f!("Found {total}, {fresh} new.", total = found.len(), fresh = fresh));
        });
    });
}

/// Takes a repository out of the window and out of the list that is kept for the next start. The folder itself is not touched.
pub fn remove(ctx: &Ctx, ui: &Ui, path: &Path) {
    ctx.registry.remove(path);
    ui.remove_view(path);
    if ui.views().is_empty() {
        ui.empty();
    }
    ui.save_session();
}

// Off the UI thread. The view's token stops git when the repository leaves the window or the window is closed.
fn load(start: &Path, cancel: &CancelToken, filter: &GraphFilter, limit: usize) -> Loaded {
    let root = Git::new(start).with_cancel(cancel.clone()).toplevel()?;
    let snapshot = read_snapshot(&Git::new(&root).with_cancel(cancel.clone()), filter, limit)?;
    Ok((root, snapshot))
}

/// Shows the repository at `path`: in the window already showing it, else in `into` (the window it was asked from), else in the
/// window the user is in, else in a new one.
pub fn open(ctx: &Ctx, path: &Path, into: Option<Ui>) {
    let key = canonical(path);
    if let Some(ui) = ctx.registry.find(&key) {
        ui.select(&key);
        ui.window.present();
        return;
    }
    let existing = into.or_else(|| Ui::active(&ctx.app));
    let created = existing.is_none();
    let ui = existing.unwrap_or_else(|| new_window(ctx));
    let cancel = CancelToken::new();
    let view = ui.add_view(&key, cancel.clone());
    ctx.registry.add(&ui, key.clone());
    ui.select(&key);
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
        finish(&ctx, &ui, &view, created, &key, job.await);
        drop(hold);
    });
}

// A window that was made for a repository that did not stay goes with it; one that was there before asks for another.
fn settle(ui: &Ui, created: bool) {
    if !ui.views().is_empty() {
        return;
    }
    if created {
        ui.window.close();
    } else {
        ui.empty();
    }
}

fn finish(
    ctx: &Ctx,
    ui: &Ui,
    view: &RepoView,
    created: bool,
    key: &Path,
    result: Result<Loaded, Box<dyn std::any::Any + Send>>,
) {
    // The repository was taken out of the window while it was being read.
    if view.cancel.is_cancelled() {
        return;
    }
    match result {
        Ok(Ok((root, snapshot))) => {
            let root = canonical(&root);
            if root != key {
                // The folder was inside a repository that is open already, here or in another window: that one is shown.
                if let Some(other) = ctx.registry.find(&root) {
                    ctx.registry.remove(key);
                    ui.remove_view(key);
                    settle(ui, created);
                    ui.save_session();
                    other.select(&root);
                    other.window.present();
                    return;
                }
                ctx.registry.rekey(key, root.clone());
                ui.rekey_view(key, &root);
                ui.save_session();
            }
            view.show(&snapshot, None);
            ui.focus_graph(view);
            live::start(ui, view, name_of(&root), root, view.cancel.clone(), snapshot);
        }
        Ok(Err(error)) if error.failure == Failure::Cancelled => {}
        Ok(Err(error)) => failed(ctx, ui, key, &error.message()),
        Err(_) => failed(ctx, ui, key, &tr("The read stopped unexpectedly.")),
    }
}

// The folder could not be read: it leaves the list, and the window says why.
fn failed(ctx: &Ctx, ui: &Ui, key: &Path, message: &str) {
    let name = name_of(key);
    ctx.registry.remove(key);
    ui.remove_view(key);
    if ui.views().is_empty() {
        ui.fail(&name, message);
    } else {
        ui.toast(&glib::markup_escape_text(&tr_f!("Cannot open {name}: {message}", name = name, message = message)));
    }
    ui.save_session();
}

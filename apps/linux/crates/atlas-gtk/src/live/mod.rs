//! Keeps a window in step with its repository: a watcher runs on its own thread, and when it says something changed the
//! repository is read again and the window shows it if the answer differs.

mod actions;
mod assist;
mod assist_pull;
mod cards;
mod commits;
mod compare;
mod health;
mod health_row;
mod lost_found;
mod lost_found_dialog;
mod merge_dialog;
mod merge_view;
mod move_dialog;
mod notes_dialog;
mod open_pull;
mod open_pull_form;
mod pick_dialog;
mod pins;
mod plan_view;
mod rebase;
mod reflog;
mod reflog_dialog;
mod refs;
mod remote;
mod search;
mod sync;
mod where_dialog;

pub use remote::{commit_for, operation_for, stage_for};

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use adw::prelude::*;
use atlas_core::diff_model::DiffTarget;
use atlas_core::graph_filter::BranchFilter;
use atlas_core::pins::{Pin, pruning_branches};
use atlas_core::read_diff::read_diff;
use atlas_core::{CancelToken, Failure, Git, GraphFilter, RepoWatcher, Snapshot, read_refs, read_snapshot};
use atlas_github::feed_build::RepoInput;
use gtk::{gio, glib};

use crate::i18n::{n_, tr};
use crate::window::{RepoView, Ui};
use crate::{feed, settings};

static NEXT: AtomicU64 = AtomicU64::new(1);

// How many more pages a reveal reads before it gives up on finding the commit.
const REVEAL_PAGES: u8 = 5;

// The watcher's thread names a window by its number and the main thread finds it here: widgets cannot cross threads.
thread_local! {
    static ALL: RefCell<HashMap<u64, Rc<Live>>> = RefCell::default();
}

struct Live {
    // The window, for what is said to the user; and the view of this repository, for everything it shows.
    ui: Ui,
    view: RepoView,
    name: String,
    root: PathBuf,
    cancel: CancelToken,
    watcher: RefCell<Option<RepoWatcher>>,
    note: Cell<Option<&'static str>>,
    shown: RefCell<(Snapshot, Option<&'static str>)>,
    busy: Cell<bool>,
    again: Cell<bool>,
    // How many commits are read: the first page, and one more for every press of "Show more commits".
    limit: Cell<usize>,
    // What this window listens to in the settings; let go of when it closes.
    handlers: RefCell<Vec<glib::SignalHandlerId>>,
    // A commit to show once it is loaded, and how many more pages may be read to find it.
    wanted: RefCell<Option<(String, u8)>>,
    // Counts the diffs asked for, so that only the answer to the last one is shown.
    diff_asked: Cell<u64>,
    // Stage, unstage and commit, in the order they were asked for, and whether one is running.
    jobs: RefCell<VecDeque<actions::Job>>,
    working: Cell<bool>,
    // Counts the ticks of Amend, so that only the last one fills the message field.
    amend_asked: Cell<u64>,
    // The last failure of a stage, unstage or commit, for the feed; cleared when the next one starts.
    failure: RefCell<Option<String>>,
    // The commit locked, by its hash, and the one the details column shows or is reading. Counts the reads asked for, so that
    // only the answer to the last one is shown; the diffs of commit files are counted apart from those of the working tree.
    locked: RefCell<Option<String>>,
    commit_shown: RefCell<Option<String>>,
    commit_asked: Cell<u64>,
    commit_diff_asked: Cell<u64>,
    // The same for the Compare page (its reads and its diffs) and for the Search page.
    compare_asked: Cell<u64>,
    compare_diff_asked: Cell<u64>,
    search_asked: Cell<u64>,
    // Reads the Branch health list again; set while that dialog is open.
    health: RefCell<Option<Rc<dyn Fn()>>>,
    // The commits set aside for this repository, and the branches the graph is limited to (all, until the user picks).
    pins: RefCell<Vec<Pin>>,
    branches: RefCell<BranchFilter>,
}

/// Calls `build` with the repositories that have a window, in the order they were opened, as the feed needs them.
pub fn with_repos<T>(build: impl FnOnce(&[RepoInput]) -> T) -> T {
    let mut all: Vec<(u64, Rc<Live>)> =
        ALL.with(|all| all.borrow().iter().map(|(id, live)| (*id, live.clone())).collect());
    all.sort_by_key(|(id, _)| *id);
    let paths: Vec<String> = all.iter().map(|(_, live)| live.root.to_string_lossy().into_owned()).collect();
    let shown: Vec<_> = all.iter().map(|(_, live)| live.shown.borrow()).collect();
    let failures: Vec<Option<String>> = all.iter().map(|(_, live)| live.failure.borrow().clone()).collect();
    let inputs: Vec<RepoInput> = all
        .iter()
        .zip(&paths)
        .zip(&shown)
        .zip(&failures)
        .map(|((((_, live), path), shown), failure)| RepoInput {
            name: &live.name,
            path,
            graph: Some(&shown.0.graph),
            status: Some(&shown.0.status),
            failure: failure.as_deref(),
        })
        .collect();
    build(&inputs)
}

fn find(id: u64) -> Option<Rc<Live>> {
    ALL.with(|all| all.borrow().get(&id).cloned())
}

/// Lets go of the reader of a repository that left its window or whose window was closed.
pub fn forget(id: u64) {
    // The watcher stops when its owner is dropped, here, after the borrow has ended.
    let live = ALL.with(|all| all.borrow_mut().remove(&id));
    if let Some(live) = &live {
        for handler in live.handlers.take() {
            settings::shared().disconnect(handler);
        }
    }
    drop(live);
    feed::poke();
}

// How many commits one page holds, from the settings.
fn page() -> usize {
    settings::shared().page_size() as usize
}

/// Fetches, pulls or pushes the repository whose reader is `id`, as the buttons of the header do.
pub fn sync(id: u64, kind: crate::remote_bar::Kind) {
    if let Some(live) = find(id) {
        sync::start(&live, kind);
    }
}

/// Fetches every repository that has a window, as the Fetch button does for the one shown. One that is busy says so in its window.
pub fn fetch_all() {
    let mut ids: Vec<u64> = ALL.with(|all| all.borrow().keys().copied().collect());
    ids.sort_unstable();
    for id in ids {
        sync(id, crate::remote_bar::Kind::Fetch);
    }
}

/// Continues the operation git is stopped in, or asks to abort it, in the repository whose reader is `id`; nothing when none is stopped.
pub fn operation(id: u64, abort: bool) {
    if let Some(live) = find(id) {
        remote::operation_in(&live, abort).ok();
    }
}

/// Opens the Undo and reflog dialog of the repository whose reader is `id`.
pub fn reflog(id: u64) {
    if let Some(live) = find(id) {
        reflog::open(&live);
    }
}

/// Opens the Lost and found dialog of the repository whose reader is `id`.
pub fn lost_found(id: u64) {
    if let Some(live) = find(id) {
        lost_found::open(&live);
    }
}

/// Opens the Branch health dialog of the repository whose reader is `id`.
pub fn health(id: u64) {
    if let Some(live) = find(id) {
        health::open(&live);
    }
}

/// Opens the form of a pull request from the branch that is checked out, in the repository whose reader is `id`.
pub fn open_pull(id: u64) {
    if let Some(live) = find(id) {
        open_pull::start(&live, None);
    }
}

/// Opens the release notes since the newest tag, in the repository whose reader is `id`.
pub fn release_notes(id: u64) {
    if let Some(live) = find(id) {
        notes_dialog::start_latest(&live);
    }
}

/// Runs what a menu of a commit or of a ref chose, in the repository whose reader is `id`.
pub fn pick(id: u64, pick: crate::pick::Pick) {
    if let Some(live) = find(id) {
        refs::pick(&live, pick);
    }
}

/// The card of a branch of the repository whose reader is `id`, for the side panel.
pub fn branch_card(id: u64, name: &str) -> Option<gtk::Widget> {
    cards::branch(id, name)
}

/// Shows a commit of the repository whose reader is `id` in its graph, as a press on a ref of the sidebar does.
pub fn reveal_in(id: u64, hash: &str) {
    if let Some(live) = find(id) {
        reveal(&live, hash);
    }
}

/// Reads the two refs of the Compare page again, when the page is entered.
pub fn refresh_compare(id: u64) {
    if let Some(live) = find(id) {
        compare::refresh(&live);
    }
}

// A commit chosen on another page: the graph is shown, and the commit in it.
fn show_in_graph(live: &Rc<Live>, hash: &str) {
    live.ui.go(crate::sidebar::Place::Graph);
    reveal(live, hash);
}

/// Starts following the repository shown in `view`, whose current content is `snapshot`.
pub fn start(ui: &Ui, view: &RepoView, name: String, root: PathBuf, cancel: CancelToken, snapshot: Snapshot) {
    // The first sight of a repository: an operation that is stopped already is not news.
    crate::notices::status_read(&name, &root, &snapshot.status);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let live = Rc::new(Live {
        ui: ui.clone(),
        view: view.clone(),
        name,
        root: root.clone(),
        cancel: cancel.clone(),
        watcher: RefCell::new(None),
        note: Cell::new(None),
        shown: RefCell::new((snapshot, None)),
        busy: Cell::new(false),
        again: Cell::new(false),
        limit: Cell::new(page()),
        handlers: RefCell::default(),
        wanted: RefCell::new(None),
        diff_asked: Cell::new(0),
        jobs: RefCell::default(),
        working: Cell::new(false),
        amend_asked: Cell::new(0),
        failure: RefCell::default(),
        locked: RefCell::default(),
        commit_shown: RefCell::default(),
        commit_asked: Cell::new(0),
        commit_diff_asked: Cell::new(0),
        compare_asked: Cell::new(0),
        compare_diff_asked: Cell::new(0),
        search_asked: Cell::new(0),
        health: RefCell::default(),
        pins: RefCell::new(pins::load(&root)),
        branches: RefCell::default(),
    });
    ALL.with(|all| all.borrow_mut().insert(id, live.clone()));
    view.set_live(id);
    feed::poke();
    view.table.connect_show_more(move || {
        if let Some(live) = find(id) {
            live.limit.set(live.limit.get() + page());
            reload(&live);
        }
    });
    // What the graph includes, or how many commits a page holds, changed in Settings: read again. A new page size starts the list over.
    let handlers = settings::shared().connect_graph_changed(move |settings, name| {
        if let Some(live) = find(id) {
            if name == "page-size" {
                live.limit.set(settings.page_size() as usize);
            }
            reload(&live);
        }
    });
    live.handlers.replace(handlers);
    // How the list draws the commits changed: the rows are made again from the same graph, and nothing is read.
    live.handlers.borrow_mut().extend(settings::shared().connect_list_changed({
        let view = view.clone();
        move |settings| view.table.set_view(settings.list_options())
    }));
    view.table.connect_branches(move |filter| {
        if let Some(live) = find(id) {
            pins::set_branches(&live, filter);
        }
    });
    view.set_pins(live.pins.borrow().clone());
    view.changes.connect_open(move |target| {
        if let Some(live) = find(id) {
            request_diff(&live, target.clone());
        }
    });
    view.table.connect_picked(move |hash| {
        if let Some(live) = find(id) {
            commits::picked(&live, hash);
        }
    });
    view.table.connect_pick(move |pick| {
        if let Some(live) = find(id) {
            refs::pick(&live, pick);
        }
    });
    view.table.connect_card(move |hash| cards::commit(id, hash));
    view.compare.connect_changed(move |choice| {
        if let Some(live) = find(id) {
            compare::ask(&live, choice);
        }
    });
    view.compare.connect_open(move |target| {
        if let Some(live) = find(id) {
            compare::request_diff(&live, target.clone());
        }
    });
    view.compare.connect_reveal(move |hash| {
        if let Some(live) = find(id) {
            show_in_graph(&live, &hash);
        }
    });
    view.search.connect_ask(move |query| {
        if let Some(live) = find(id) {
            search::ask(&live, query);
        }
    });
    view.search.connect_reveal(move |hash| {
        if let Some(live) = find(id) {
            show_in_graph(&live, &hash);
        }
    });
    view.graph.connect_open(move |target| {
        if let Some(live) = find(id) {
            commits::request_diff(&live, target.clone());
        }
    });
    // A commit that was locked before the window followed its repository (a capture does this) stays locked.
    if let Some(hash) = view.table.locked_hash() {
        live.locked.replace(Some(hash));
    }
    let first = live.shown.borrow().0.graph.clone();
    commits::sync_selection(&live, &first);
    view.changes.connect_stage(move |request| {
        if let Some(live) = find(id) {
            actions::enqueue(&live, actions::Job::Stage(request));
        }
    });
    view.changes.connect_discard(move |targets| {
        if let Some(live) = find(id) {
            refs::discard(&live, targets);
        }
    });
    view.changes.commit_box().connect_commit(move |message, amend| {
        if let Some(live) = find(id) {
            actions::enqueue(&live, actions::Job::Commit { message, amend });
        }
    });
    view.changes.commit_box().connect_write(move |amend| {
        if let Some(live) = find(id) {
            assist::write_message(&live, amend);
        }
    });
    view.changes.commit_box().connect_continue(move |kind| {
        if let Some(live) = find(id) {
            actions::enqueue(&live, actions::Job::Continue(kind));
        }
    });
    view.changes.commit_box().connect_abort(move |kind| {
        if let Some(live) = find(id) {
            actions::abort(&live, kind);
        }
    });
    view.changes.commit_box().connect_amend(move |on| {
        if let Some(live) = find(id) {
            actions::amend_toggled(&live, on);
        }
    });
    glib::spawn_future_local(async move {
        let started = gio::spawn_blocking(move || {
            let git = Git::new(root).with_cancel(cancel);
            RepoWatcher::start(&git, move || {
                glib::MainContext::default().invoke(move || {
                    if let Some(live) = find(id) {
                        reload(&live);
                    }
                });
            })
        })
        .await;
        let note = match started {
            Ok(Ok(watcher)) => {
                let note = watcher.incomplete().then_some(n_("some folders are not watched"));
                live.watcher.replace(Some(watcher));
                note
            }
            Ok(Err(error)) => {
                eprintln!("git-atlas: not watching {}: {error}", live.root.display());
                Some(n_("changes are not followed"))
            }
            Err(_) => Some(n_("changes are not followed")),
        };
        live.note.set(note);
        // What changed between the first read and the watch being in place is caught by one more read.
        reload(&live);
    });
}

fn reload(live: &Rc<Live>) {
    if live.cancel.is_cancelled() {
        return;
    }
    if live.busy.replace(true) {
        live.again.set(true);
        return;
    }
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel) = (live.root.clone(), live.cancel.clone());
        let limit = live.limit.get();
        let filter = GraphFilter { branches: live.branches.borrow().clone(), ..settings::shared().graph_filter() };
        let read = gio::spawn_blocking(move || {
            let git = Git::new(root).with_cancel(cancel);
            // A branch that was picked and is gone would leave the graph empty: git refuses the list and that reads as an unborn branch.
            // The ones that are left are kept, and none left means all of them; the filter of the window follows.
            let mut filter = filter;
            let mut pruned = None;
            if matches!(filter.branches, BranchFilter::Only(_))
                && let Ok(refs) = read_refs(&git)
            {
                let all: Vec<String> =
                    refs.branches.iter().chain(&refs.remotes).map(|record| record.name.clone()).collect();
                let next = pruning_branches(&filter.branches, &all);
                if next != filter.branches {
                    filter.branches = next.clone();
                    pruned = Some(next);
                }
            }
            (read_snapshot(&git, &filter, limit), pruned)
        })
        .await;
        live.busy.set(false);
        match read {
            Ok((Ok(snapshot), pruned)) => {
                if let Some(pruned) = pruned {
                    live.branches.replace(pruned.clone());
                    live.view.set_branch_filter(pruned);
                }
                let note = live.note.get();
                if !live.cancel.is_cancelled() {
                    crate::notices::status_read(&live.name, &live.root, &snapshot.status);
                }
                let changed = *live.shown.borrow() != (snapshot.clone(), note);
                if changed && !live.cancel.is_cancelled() {
                    // A push from anywhere (a terminal, an editor) shows in the repository: the pull requests are asked for at once and
                    // then every 20 seconds, as after a push the process list saw.
                    if crate::pulls::push_landed(&live.shown.borrow().0.status, &snapshot.status) {
                        crate::pulls::shared().pushed();
                    }
                    live.view.show(&snapshot, note);
                    live.shown.replace((snapshot.clone(), note));
                    // The refs of a comparison on screen moved with the repository.
                    if live.view.compare.widget().is_mapped() {
                        compare::refresh(&live);
                    }
                    feed::poke();
                }
                commits::sync_selection(&live, &snapshot.graph);
                // The open diff is read again whether or not the status differs: a file can change without its counts changing.
                if let Some(target) = live.view.changes.current() {
                    request_diff(&live, target);
                }
                settle(&live, snapshot.graph.has_more);
            }
            // The window was closed.
            Ok((Err(error), _)) if error.failure == Failure::Cancelled => return,
            // A repository in the middle of a rebase or a deletion can fail a read: the next change reads again.
            Ok((Err(error), _)) => eprintln!("git-atlas: could not refresh {}: {error}", live.root.display()),
            Err(_) => eprintln!("git-atlas: the refresh of {} stopped unexpectedly", live.root.display()),
        }
        if live.again.replace(false) {
            reload(&live);
        }
    });
}

/// Reads the diff of a file off the UI thread and hands it to the Changes page, unless a later request has been made since.
fn request_diff(live: &Rc<Live>, target: DiffTarget) {
    let asked = live.diff_asked.get() + 1;
    live.diff_asked.set(asked);
    let live = live.clone();
    glib::spawn_future_local(async move {
        let (root, cancel, wanted) = (live.root.clone(), live.cancel.clone(), target.clone());
        let read = gio::spawn_blocking(move || read_diff(&Git::new(root).with_cancel(cancel), &wanted)).await;
        if live.diff_asked.get() != asked || live.cancel.is_cancelled() {
            return;
        }
        let result = match read {
            Ok(Ok(diff)) => Ok(diff),
            Ok(Err(error)) if error.failure == Failure::Cancelled => return,
            Ok(Err(error)) => Err(error.message()),
            Err(_) => Err(tr("The read stopped unexpectedly.")),
        };
        live.view.changes.diff_ready(&target, result);
    });
}

/// Shows a commit in the graph, reading older pages until it is there or a few pages have gone by.
fn reveal(live: &Rc<Live>, hash: &str) {
    if live.view.table.select(hash) {
        live.wanted.take();
        return;
    }
    live.wanted.replace(Some((hash.to_string(), REVEAL_PAGES)));
    let has_more = live.shown.borrow().0.graph.has_more;
    settle(live, has_more);
}

// After a read: the wanted commit is shown if it arrived, else one more page is asked for, else the search ends.
fn settle(live: &Rc<Live>, has_more: bool) {
    let Some((hash, pages)) = live.wanted.take() else { return };
    if live.view.table.select(&hash) {
        return;
    }
    if has_more && pages > 0 {
        live.wanted.replace(Some((hash, pages - 1)));
        live.limit.set(live.limit.get() + page());
        reload(live);
    } else {
        live.view.give_up(&hash);
        live.ui.toast(&tr("That commit is not among the commits loaded."));
    }
}

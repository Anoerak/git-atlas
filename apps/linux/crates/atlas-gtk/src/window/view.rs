//! One repository in a window: its graph, its changes and what it shows while it is being read. A window holds a view for each
//! repository it has open and shows one of them; the others keep their rows, their selection and their diff as they were.

use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_core::diff_model::change_count;
use atlas_core::focus::plan_focus_for;
use atlas_core::graph_filter::BranchFilter;
use atlas_core::pins::Pin;
use atlas_core::{CancelToken, GraphData, RefRecord, RefsData, Snapshot};
use gtk::{gdk, glib};

use super::Ui;
use super::UiWeak;
use crate::changes::ChangesPage;
use crate::compare::ComparePage;
use crate::graph::{GraphPage, GraphTable};
use crate::i18n::tr;
use crate::remote_bar::{Kind, State as RemoteState};
use crate::search::SearchPage;
use crate::sidebar::Place;
use crate::status_line::{self, Plan};

/// The names the two drop-downs of Compare offer: the branches, then the remote branches, then the tags.
fn ref_names(refs: &RefsData) -> Vec<String> {
    refs.branches.iter().chain(&refs.remotes).chain(&refs.tags).map(|record| record.name.clone()).collect()
}

/// The name a repository goes by: the last part of its folder.
pub fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned())
}

pub struct ViewParts {
    ui: UiWeak,
    root: RefCell<PathBuf>,
    name: RefCell<String>,
    pub table: GraphTable,
    pub graph: GraphPage,
    pub changes: ChangesPage,
    pub compare: ComparePage,
    pub search: SearchPage,
    // Stops what git is doing for this repository when it is taken out of the window or the window is closed.
    pub cancel: CancelToken,
    // The pages of the repository, and a blank one while it is being read.
    pages: gtk::Stack,
    loaded: Cell<bool>,
    // The commits ahead of and behind the upstream, and the run of Fetch, Pull or Push in progress, for the buttons of the header.
    ahead_behind: Cell<(u32, u32)>,
    syncing: Cell<Option<Kind>>,
    // What the status line says about it, and its count of changes, for when it is the one shown.
    plan: RefCell<Plan>,
    count: Cell<usize>,
    // The reader that keeps it up to date; zero until it starts.
    live: Cell<u64>,
    // What the view shows, so that a branch can be put in focus without reading the repository again.
    shown: RefCell<Option<(GraphData, RefsData)>>,
    // The branch kept in focus, by its full ref name: its commits change with every read.
    target: RefCell<Option<String>>,
    // The commits set aside, and the branches the graph is limited to: the sidebar and the header of the graph show them.
    pins: RefCell<Vec<Pin>>,
    branches: RefCell<BranchFilter>,
}

#[derive(Clone)]
pub struct RepoView(Rc<ViewParts>);

pub struct RepoViewWeak(Weak<ViewParts>);

impl Clone for RepoViewWeak {
    fn clone(&self) -> Self {
        RepoViewWeak(self.0.clone())
    }
}

impl Deref for RepoView {
    type Target = ViewParts;

    fn deref(&self) -> &ViewParts {
        &self.0
    }
}

impl RepoViewWeak {
    pub fn upgrade(&self) -> Option<RepoView> {
        self.0.upgrade().map(RepoView)
    }
}

impl RepoView {
    pub fn new(ui: &Ui, root: &Path, cancel: CancelToken) -> Self {
        let (table, changes) = (GraphTable::new(), ChangesPage::new());
        let graph = GraphPage::new(table.widget());
        // The least width is the visible page's: by default a stack asks for the widest of its pages.
        let pages = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        pages.add_named(graph.widget(), Some("graph"));
        pages.add_named(changes.widget(), Some("changes"));
        let (compare, search) = (ComparePage::new(), SearchPage::new());
        pages.add_named(compare.widget(), Some("compare"));
        pages.add_named(search.widget(), Some("search"));
        pages.add_named(&gtk::Box::new(gtk::Orientation::Vertical, 0), Some("blank"));
        pages.set_visible_child_name("blank");
        let name = name_of(root);
        let view = RepoView(Rc::new(ViewParts {
            ui: ui.downgrade(),
            root: RefCell::new(root.to_path_buf()),
            plan: RefCell::new(status_line::plain(&name, &tr("Reading"))),
            name: RefCell::new(name),
            table,
            graph,
            changes,
            compare,
            search,
            cancel,
            pages,
            loaded: Cell::new(false),
            ahead_behind: Cell::new((0, 0)),
            syncing: Cell::new(None),
            count: Cell::new(0),
            live: Cell::new(0),
            shown: RefCell::default(),
            target: RefCell::default(),
            pins: RefCell::default(),
            branches: RefCell::default(),
        }));
        view.table.set_view(crate::settings::shared().list_options());
        view.wire();
        view
    }

    fn wire(&self) {
        let weak = self.downgrade();
        self.table.connect_clear_focus({
            let weak = weak.clone();
            move || {
                if let Some(view) = weak.upgrade() {
                    view.clear_focus();
                }
            }
        });
        // The uncommitted row of the graph leads to the files it stands for.
        self.table.connect_open_changes({
            let weak = weak.clone();
            move || {
                if let Some(ui) = weak.upgrade().and_then(|view| view.ui.upgrade()) {
                    ui.go(Place::Changes);
                }
            }
        });
        // Escape in the commit box gives the keyboard back to the files.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, _| match (key == gdk::Key::Escape, weak.upgrade()) {
            (true, Some(view)) => {
                view.changes.focus_list();
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        });
        self.changes.commit_box().widget().add_controller(keys);
    }

    pub fn downgrade(&self) -> RepoViewWeak {
        RepoViewWeak(Rc::downgrade(&self.0))
    }

    pub fn same(&self, other: &RepoView) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn widget(&self) -> &gtk::Stack {
        &self.pages
    }

    pub fn root(&self) -> PathBuf {
        self.root.borrow().clone()
    }

    pub fn name(&self) -> String {
        self.name.borrow().clone()
    }

    pub fn loaded(&self) -> bool {
        self.loaded.get()
    }

    pub fn plan(&self) -> Plan {
        self.plan.borrow().clone()
    }

    pub fn count(&self) -> usize {
        self.count.get()
    }

    pub fn pins(&self) -> Vec<Pin> {
        self.pins.borrow().clone()
    }

    pub fn branch_filter(&self) -> BranchFilter {
        self.branches.borrow().clone()
    }

    /// The commits set aside changed: a pinned commit stays out of a run, and the sidebar lists them.
    pub fn set_pins(&self, pins: Vec<Pin>) {
        self.table.set_pinned(pins.iter().map(|pin| pin.hash.clone()).collect());
        self.pins.replace(pins);
        self.changed();
    }

    /// The branches the graph draws changed: the header and the eyes of the sidebar follow. The graph is read by the caller.
    pub fn set_branch_filter(&self, filter: BranchFilter) {
        self.branches.replace(filter);
        if let Some(refs) = self.refs() {
            self.show_branches(&refs);
        }
        self.changed();
    }

    // The names the list of branches in the header of the graph offers.
    fn show_branches(&self, refs: &RefsData) {
        let names = |records: &[RefRecord]| records.iter().map(|record| record.name.clone()).collect::<Vec<_>>();
        self.table.set_branches(names(&refs.branches), names(&refs.remotes), &self.branches.borrow());
    }

    pub fn refs(&self) -> Option<RefsData> {
        self.shown.borrow().as_ref().map(|(_, refs)| refs.clone())
    }

    /// What the Fetch, Pull and Push buttons show for this repository.
    pub fn remote_state(&self) -> RemoteState {
        let (ahead, behind) = self.ahead_behind.get();
        RemoteState { ahead, behind, running: self.syncing.get() }
    }

    /// A run of Fetch, Pull or Push starts or ends: the buttons follow.
    pub fn set_syncing(&self, kind: Option<Kind>) {
        self.syncing.set(kind);
        self.changed();
    }

    pub fn live_id(&self) -> u64 {
        self.live.get()
    }

    pub fn set_live(&self, id: u64) {
        self.live.set(id);
    }

    /// The folder was inside a repository: the view stands for the repository from here on.
    pub fn rekey(&self, root: PathBuf) {
        self.name.replace(name_of(&root));
        self.root.replace(root);
    }

    /// Stops what the view is doing: git is told to stop, and its reader lets go.
    pub fn stop(&self) {
        self.cancel.cancel();
        crate::live::forget(self.live.get());
        self.live.set(0);
    }

    /// Puts on screen what the place calls for: a page of the repository once it is read, else a blank page.
    pub fn arrange(&self, place: Place) {
        let page = match place {
            Place::Graph if self.loaded.get() => "graph",
            Place::Changes if self.loaded.get() => "changes",
            Place::Compare if self.loaded.get() => "compare",
            Place::Search if self.loaded.get() => "search",
            _ => "blank",
        };
        self.pages.set_visible_child_name(page);
        // The refs may have moved since the page was left.
        if place == Place::Compare && self.loaded.get() {
            crate::live::refresh_compare(self.live.get());
        }
    }

    /// A narrow window folds the column of the commit's details over the list, and a wide one gives it back.
    pub fn set_narrow(&self, narrow: bool) {
        let split = self.graph.split();
        if narrow {
            split.set_collapsed(true);
            split.set_show_sidebar(false);
        } else {
            split.set_collapsed(false);
        }
    }

    /// `note` is a caution for the status line, such as that changes are not followed.
    pub fn show(&self, snapshot: &Snapshot, note: Option<&str>) {
        let (graph, refs) = (&snapshot.graph, &snapshot.refs);
        let commits = graph.has_more.then(|| graph.rows.iter().filter(|row| row.wip.is_none()).count());
        self.plan.replace(status_line::repository(
            &self.name(),
            &snapshot.status,
            commits,
            note,
            glib::real_time() / 1000,
        ));
        self.count.set(change_count(&snapshot.status));
        self.ahead_behind.set((snapshot.status.ahead, snapshot.status.behind));
        self.table.set_menu_branches(refs);
        self.table.set(graph);
        self.show_branches(refs);
        self.changes.set_status(&snapshot.status);
        self.compare.set_names(&ref_names(refs));
        self.search.set_loaded(graph.rows.iter().filter(|row| row.wip.is_none()).count());
        self.shown.replace(Some((graph.clone(), refs.clone())));
        self.refocus();
        self.loaded.set(true);
        self.changed();
    }

    // The window hears of it, and shows it if this is the repository it shows.
    fn changed(&self) {
        if let Some(ui) = self.ui.upgrade() {
            ui.view_changed(self);
        }
    }

    /// The record of the branch in focus, as the refs say now.
    fn target_record(&self) -> Option<(RefRecord, GraphData, RefsData)> {
        let target = self.target.borrow();
        let (graph, refs) = self.shown.borrow().clone()?;
        let record = refs
            .branches
            .iter()
            .chain(&refs.remotes)
            .find(|record| Some(record.full_name.as_str()) == target.as_deref())?
            .clone();
        Some((record, graph, refs))
    }

    /// Keeps the branch in focus across reads: its commits are planned again, and the focus ends when the branch is gone. A
    /// branch whose tip is older than the commits loaded waits for them: nothing fades before they are there.
    fn refocus(&self) {
        let Some((record, graph, refs)) = self.target_record() else {
            self.target.take();
            return self.table.set_focus(None);
        };
        if graph.has_more && !graph.rows.iter().any(|row| row.hash == record.hash) {
            return self.table.set_focus(None);
        }
        let plan = plan_focus_for(&graph.rows, &refs, &record);
        if plan.is_none() {
            self.target.take();
        }
        self.table.set_focus(plan);
    }

    /// The search for a commit ended without it: a focus that was waiting for it ends too.
    pub fn give_up(&self, hash: &str) {
        if self.target_record().is_some_and(|(record, ..)| record.hash == hash) {
            self.clear_focus();
        }
    }

    pub fn focus_on(&self, record: &RefRecord) {
        self.target.replace(Some(record.full_name.clone()));
        self.refocus();
    }

    pub fn clear_focus(&self) {
        self.target.take();
        self.table.set_focus(None);
    }
}

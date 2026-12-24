use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_core::focus::plan_focus_for;
use atlas_core::diff_model::change_count;
use atlas_core::{GraphData, RefRecord, RefsData, Snapshot};
use gtk::{gio, glib};

mod keys;

use crate::changes::ChangesPage;
use crate::graph::{GraphPage, GraphTable};
use crate::open::Ctx;
use crate::pulls::PullsPage;
use crate::sidebar::{Place, Sidebar};
use crate::status_line::{self, StatusLine};
use atlas_github::scopes::PullsScope;

// Only the last breakpoint whose condition holds applies, and they do not add up: each one repeats what the wider ones do. In order,
// from the widest: the column of the selected commit and the inspector of a pull request cover their table instead of sitting beside
// it and start hidden; the end of the status line of the pull requests goes; the sidebar covers the page instead of sitting beside
// it; the status line of the repository drops the name and the fetch age.
const NARROW: [&str; 4] = ["max-width: 1000px", "max-width: 900px", "max-width: 860px", "max-width: 820px"];

pub struct Parts {
    pub window: adw::ApplicationWindow,
    pub table: GraphTable,
    pub graph: GraphPage,
    pub changes: ChangesPage,
    pub sidebar: Sidebar,
    pub pulls: PullsPage,
    // The pages of the repository, the pull requests, and what stands in for the repository's while there is none.
    pages: gtk::Stack,
    // The status line of the repository and the one of the pull requests.
    title: gtk::Stack,
    status: StatusLine,
    split: adw::OverlaySplitView,
    details: gtk::ToggleButton,
    // The message or the blank page that stands in for the repository's pages, until a repository is shown.
    message: adw::StatusPage,
    idle: Cell<&'static str>,
    place: Cell<Place>,
    loaded: Cell<bool>,
    name: RefCell<String>,
    toasts: adw::ToastOverlay,
    // What the window shows, so that a branch can be put in focus without reading the repository again.
    shown: RefCell<Option<(GraphData, RefsData)>>,
    // The branch kept in focus, by its full ref name: its commits change with every read.
    target: RefCell<Option<String>>,
}

/// One repository window: a header with the open button, the repository name and a status line, and the content below.
#[derive(Clone)]
pub struct Ui(Rc<Parts>);

pub struct UiWeak(Weak<Parts>);

impl Deref for Ui {
    type Target = Parts;

    fn deref(&self) -> &Parts {
        &self.0
    }
}

impl UiWeak {
    pub fn upgrade(&self) -> Option<Ui> {
        self.0.upgrade().map(Ui)
    }
}

impl Ui {
    pub fn new(ctx: &Ctx, on_open: impl Fn(&Ui) + 'static) -> Self {
        let status = StatusLine::new();
        let header = adw::HeaderBar::new();
        let open = gtk::Button::builder().icon_name("folder-open-symbolic").tooltip_text("Open a repository").build();
        let toggle = gtk::ToggleButton::builder().icon_name("sidebar-show-symbolic").tooltip_text("Pull requests, inbox, pages, branches, remotes, tags and stashes").active(true).build();
        header.pack_start(&open);
        header.pack_start(&toggle);
        let menu = gio::Menu::new();
        menu.append(Some("GitHub account…"), Some("app.github-account"));
        let sso = gio::MenuItem::new(Some("Authorize Token for SSO…"), Some("app.authorize-sso"));
        sso.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant()));
        menu.append_item(&sso);
        menu.append(Some("Settings"), Some("app.settings"));
        menu.append(Some("Keyboard Shortcuts"), Some("app.shortcuts"));
        menu.append(Some("Quit"), Some("app.quit"));
        header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Main menu").build());
        let details = gtk::ToggleButton::builder().icon_name("sidebar-show-right-symbolic").tooltip_text("Show or hide the commit details").visible(false).build();
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.add_top_bar(&crate::restart::banner());
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&view));
        let window = adw::ApplicationWindow::builder().application(&ctx.app).title("Git Atlas").default_width(1180).default_height(700).content(&toasts).build();

        let (table, changes, sidebar) = (GraphTable::new(), ChangesPage::new(), Sidebar::new());
        let pulls = PullsPage::new(ctx, &window, &sidebar);
        // The same buttons for each page, right to left: the pull requests' refresh, inspector and conversation, or the commit details.
        for button in pulls.header_buttons() {
            header.pack_end(button);
        }
        header.pack_end(&details);
        let title = gtk::Stack::builder().hhomogeneous(false).build();
        title.add_named(status.widget(), Some("repo"));
        title.add_named(pulls.status_widget(), Some("pulls"));
        header.set_title_widget(Some(&title));

        // The least width is the visible page's: by default a stack asks for the widest of its pages.
        let pages = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        let graph = GraphPage::new(table.widget());
        let message = adw::StatusPage::new();
        pages.add_named(graph.widget(), Some("graph"));
        pages.add_named(changes.widget(), Some("changes"));
        pages.add_named(pulls.widget(), Some("pulls"));
        pages.add_named(&message, Some("message"));
        pages.add_named(&gtk::Box::new(gtk::Orientation::Vertical, 0), Some("blank"));
        let split = adw::OverlaySplitView::builder().sidebar(sidebar.widget()).content(&pages).min_sidebar_width(200.0).max_sidebar_width(300.0).build();
        view.set_content(Some(&split));
        toggle.bind_property("active", &split, "show-sidebar").bidirectional().sync_create().build();
        crate::pane::bind(&details, graph.split(), "commit-details");
        let (inspector, tail) = pulls.narrow_parts();
        for (level, condition) in NARROW.iter().enumerate() {
            let Ok(condition) = adw::BreakpointCondition::parse(condition) else { continue };
            let breakpoint = adw::Breakpoint::new(condition);
            let fold = |widget: &gtk::Widget, property: &str, value: bool| breakpoint.add_setter(widget, property, Some(&value.to_value()));
            for details in [graph.split().upcast_ref::<gtk::Widget>(), inspector.upcast_ref()] {
                fold(details, "collapsed", true);
                fold(details, "show-sidebar", false);
            }
            if level >= 1 {
                fold(tail.upcast_ref(), "visible", false);
            }
            if level >= 2 {
                fold(split.upcast_ref(), "collapsed", true);
                fold(split.upcast_ref(), "show-sidebar", false);
            }
            if level >= 3 {
                for part in status.narrow_parts() {
                    fold(part.upcast_ref(), "visible", false);
                }
            }
            window.add_breakpoint(breakpoint);
        }

        let ui = Ui(Rc::new(Parts {
            window,
            table,
            graph,
            changes,
            sidebar,
            pulls,
            pages,
            title,
            status,
            split,
            details,
            message,
            idle: Cell::new("blank"),
            place: Cell::new(Place::Graph),
            loaded: Cell::new(false),
            name: RefCell::default(),
            toasts,
            shown: RefCell::default(),
            target: RefCell::default(),
        }));
        // The widgets must not keep their own window alive, so their handlers hold it weakly. Something has to hold it
        // strongly, or a window nobody else keeps (an empty one, a failed read) loses its handlers at once: until it is destroyed.
        let keep = Rc::new(RefCell::new(Some(ui.clone())));
        ui.window.connect_destroy(move |_| drop(keep.borrow_mut().take()));
        let weak = ui.downgrade();
        open.connect_clicked({
            let weak = ui.downgrade();
            move |_| {
                if let Some(ui) = weak.upgrade() {
                    on_open(&ui);
                }
            }
        });
        ui.table.connect_clear_focus({
            let weak = ui.downgrade();
            move || {
                if let Some(ui) = weak.upgrade() {
                    ui.clear_focus();
                }
            }
        });
        ui.sidebar.connect_place({
            let weak = ui.downgrade();
            move |place| {
                if let Some(ui) = weak.upgrade() {
                    ui.go(*place);
                }
            }
        });
        // The same places as the macOS app's Go menu: the first pull request list, the inbox, the graph and the changes.
        let go = |name: &str, place: Place| {
            let weak = ui.downgrade();
            gio::ActionEntry::builder(name)
                .activate(move |_: &adw::ApplicationWindow, _, _| {
                    if let Some(ui) = weak.upgrade() {
                        ui.go(place);
                        if place == Place::Inbox {
                            ui.pulls.focus_inbox();
                        }
                    }
                })
                .build()
        };
        ui.window.add_action_entries([go("go-needs-you", Place::Pulls(PullsScope::NeedsYou)), go("go-inbox", Place::Inbox), go("go-graph", Place::Graph), go("go-changes", Place::Changes)]);
        // A click on a notice: the pull request in the list that holds it, or its page on GitHub when no list does (it was merged).
        let show_pull = gio::ActionEntry::builder("show-pull")
            .parameter_type(Some(glib::VariantTy::STRING))
            .activate({
                let weak = ui.downgrade();
                move |_: &adw::ApplicationWindow, _, url| {
                    let Some(url) = url.and_then(|url| url.str().map(String::from)) else { return };
                    if let Some(ui) = weak.upgrade()
                        && !ui.show_pull(&url)
                    {
                        crate::github::open_uri(&url);
                    }
                }
            })
            .build();
        ui.window.add_action_entries([show_pull]);
        keys::register(&ui);
        // The uncommitted row of the graph leads to the files it stands for.
        ui.table.connect_open_changes(move || {
            if let Some(ui) = weak.upgrade() {
                ui.go(Place::Changes);
            }
        });
        ui.arrange();
        ui
    }

    pub fn downgrade(&self) -> UiWeak {
        UiWeak(Rc::downgrade(&self.0))
    }

    fn headline(&self, name: &str, plan: &status_line::Plan) {
        self.name.replace(name.to_string());
        self.retitle();
        self.status.set(plan);
    }

    fn say(&self, name: &str, text: &str) {
        self.headline(name, &status_line::plain(if name.is_empty() { "Git Atlas" } else { name }, text));
    }

    // The window's title is the repository's name, or the page of the pull requests that shows.
    fn retitle(&self) {
        let name = self.name.borrow();
        let title = match self.place.get() {
            Place::Pulls(_) => "Pull requests",
            Place::Inbox => "Inbox",
            Place::Graph | Place::Changes if name.is_empty() => "Git Atlas",
            Place::Graph | Place::Changes => name.as_str(),
        };
        self.window.set_title(Some(title));
    }

    /// Puts on screen what the place and the repository call for: a page of the repository once one is shown, else the message or the
    /// blank page; the pull requests need no repository.
    fn arrange(&self) {
        let place = self.place.get();
        let loaded = self.loaded.get();
        let git = matches!(place, Place::Graph | Place::Changes);
        self.pages.set_visible_child_name(match place {
            Place::Pulls(_) | Place::Inbox => "pulls",
            Place::Graph if loaded => "graph",
            Place::Changes if loaded => "changes",
            _ => self.idle.get(),
        });
        self.title.set_visible_child_name(if git { "repo" } else { "pulls" });
        self.details.set_visible(place == Place::Graph && loaded);
        self.pulls.show(place);
        self.retitle();
    }

    /// Goes to a page of the repository, a list of pull requests or the inbox.
    pub fn go(&self, place: Place) {
        self.place.set(place);
        self.sidebar.set_place(place);
        self.arrange();
        // Over the page, the sidebar has done its job once a place is chosen.
        if self.split.is_collapsed() {
            self.split.set_show_sidebar(false);
        }
    }

    /// Shows the pull request locked, in the first list that holds it. False when none does: it left the open lists, or they are not read.
    pub fn show_pull(&self, url: &str) -> bool {
        let Some(sections) = crate::pulls::shared().sections() else { return false };
        let Some(scope) = atlas_github::scopes::scope_of(&sections, url) else { return false };
        self.go(Place::Pulls(scope));
        self.pulls.reveal(url)
    }

    // The window holds no repository: the rows of its pages are not there, and `page` is what the Git places show.
    fn without_repository(&self, page: &'static str) {
        self.loaded.set(false);
        self.idle.set(page);
        self.sidebar.set_git(false);
        self.arrange();
    }

    fn message(&self, icon: &str, title: &str, description: &str) {
        self.message.set_icon_name(Some(icon));
        self.message.set_title(title);
        self.message.set_description(Some(description));
        self.without_repository("message");
    }

    pub fn empty(&self) {
        self.say("", "");
        self.message("folder-symbolic", "Open a repository", "Choose a folder that holds a git repository, or start Git Atlas with its path.");
    }

    pub fn reading(&self, name: &str) {
        self.say(name, "Reading");
        self.without_repository("blank");
    }

    /// `note` is a caution for the status line, such as that changes are not followed.
    pub fn show(&self, name: &str, snapshot: &Snapshot, note: Option<&str>) {
        let (graph, refs) = (&snapshot.graph, &snapshot.refs);
        let count = change_count(&snapshot.status);
        let commits = graph.has_more.then(|| graph.rows.iter().filter(|row| row.wip.is_none()).count());
        let plan = status_line::repository(name, &snapshot.status, commits, note, glib::real_time() / 1000);
        self.headline(name, &plan);
        self.table.set(graph);
        self.sidebar.set(refs);
        self.sidebar.set_change_count(count);
        self.changes.set_status(&snapshot.status);
        self.shown.replace(Some((graph.clone(), refs.clone())));
        self.refocus();
        if !self.loaded.replace(true) {
            self.sidebar.set_git(true);
            self.arrange();
        }
    }

    /// The record of the branch in focus, as the refs say now.
    fn target_record(&self) -> Option<(RefRecord, GraphData, RefsData)> {
        let target = self.target.borrow();
        let (graph, refs) = self.shown.borrow().clone()?;
        let record = refs.branches.iter().chain(&refs.remotes).find(|record| Some(record.full_name.as_str()) == target.as_deref())?.clone();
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

    pub fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }

    pub fn fail(&self, name: &str, message: &str) {
        self.say(name, "");
        self.message("dialog-warning-symbolic", "Cannot open this folder", &glib::markup_escape_text(message));
    }
}

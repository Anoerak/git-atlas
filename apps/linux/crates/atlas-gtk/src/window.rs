use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use atlas_core::focus::plan_focus_for;
use atlas_core::diff_model::change_count;
use atlas_core::{GraphData, RefRecord, RefsData, Snapshot};
use gtk::{gio, glib};

use crate::changes::ChangesPage;
use crate::graph::{GraphPage, GraphTable};
use crate::sidebar::{Page, Sidebar};
use crate::status_line::{self, StatusLine};

// Narrower than this the sidebar covers the graph instead of sitting beside it.
const COLLAPSE_BELOW: &str = "max-width: 860px";
// Narrower than this the column of the selected commit covers the graph instead of sitting beside it, and starts hidden.
const DETAILS_COLLAPSE_BELOW: &str = "max-width: 1000px";
// Narrower than this the status line drops the repository name and the fetch age.
const SHORTEN_BELOW: &str = "max-width: 820px";

pub struct Parts {
    pub window: adw::ApplicationWindow,
    pub table: GraphTable,
    pub graph: GraphPage,
    pub changes: ChangesPage,
    pub sidebar: Sidebar,
    pages: gtk::Stack,
    view: adw::ToolbarView,
    status: StatusLine,
    split: adw::OverlaySplitView,
    toggle: gtk::ToggleButton,
    details: gtk::ToggleButton,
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
    pub fn new(app: &adw::Application, on_open: impl Fn(&Ui) + 'static) -> Self {
        let status = StatusLine::new();
        let header = adw::HeaderBar::builder().title_widget(status.widget()).build();
        let open = gtk::Button::builder().icon_name("folder-open-symbolic").tooltip_text("Open a repository").build();
        let toggle = gtk::ToggleButton::builder().icon_name("sidebar-show-symbolic").tooltip_text("Branches, remotes, tags and stashes").active(true).visible(false).build();
        header.pack_start(&open);
        header.pack_start(&toggle);
        let menu = gio::Menu::new();
        menu.append(Some("Pull requests"), Some("app.pull-requests"));
        menu.append(Some("GitHub account…"), Some("app.github-account"));
        menu.append(Some("Settings"), Some("app.settings"));
        menu.append(Some("Quit"), Some("app.quit"));
        header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Main menu").build());
        let details = gtk::ToggleButton::builder().icon_name("sidebar-show-right-symbolic").tooltip_text("Show or hide the commit details").visible(false).build();
        header.pack_end(&details);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&view));
        let window = adw::ApplicationWindow::builder().application(app).title("Git Atlas").default_width(1180).default_height(700).content(&toasts).build();

        let (table, changes, sidebar) = (GraphTable::new(), ChangesPage::new(), Sidebar::new());
        let pages = gtk::Stack::new();
        let graph = GraphPage::new(table.widget());
        pages.add_named(graph.widget(), Some("graph"));
        pages.add_named(changes.widget(), Some("changes"));
        let split = adw::OverlaySplitView::builder().sidebar(sidebar.widget()).content(&pages).min_sidebar_width(200.0).max_sidebar_width(300.0).build();
        toggle.bind_property("active", &split, "show-sidebar").bidirectional().sync_create().build();
        if let Ok(condition) = adw::BreakpointCondition::parse(COLLAPSE_BELOW) {
            let narrow = adw::Breakpoint::new(condition);
            narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
            narrow.add_setter(&split, "show-sidebar", Some(&false.to_value()));
            window.add_breakpoint(narrow);
        }
        if let Ok(condition) = adw::BreakpointCondition::parse(SHORTEN_BELOW) {
            let short = adw::Breakpoint::new(condition);
            for part in status.narrow_parts() {
                short.add_setter(part, "visible", Some(&false.to_value()));
            }
            window.add_breakpoint(short);
        }

        if let Ok(condition) = adw::BreakpointCondition::parse(DETAILS_COLLAPSE_BELOW) {
            let narrow = adw::Breakpoint::new(condition);
            narrow.add_setter(graph.split(), "collapsed", Some(&true.to_value()));
            narrow.add_setter(graph.split(), "show-sidebar", Some(&false.to_value()));
            window.add_breakpoint(narrow);
        }
        crate::pane::bind(&details, graph.split(), "commit-details");

        let ui = Ui(Rc::new(Parts { window, table, graph, changes, sidebar, pages, view, status, split, toggle, details, toasts, shown: RefCell::default(), target: RefCell::default() }));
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
        ui.sidebar.connect_page({
            let weak = ui.downgrade();
            move |page| {
                if let Some(ui) = weak.upgrade() {
                    ui.set_page(*page);
                }
            }
        });
        // The uncommitted row of the graph leads to the files it stands for.
        ui.table.connect_open_changes(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page(Page::Changes);
            }
        });
        ui
    }

    pub fn downgrade(&self) -> UiWeak {
        UiWeak(Rc::downgrade(&self.0))
    }

    fn headline(&self, name: &str, plan: &status_line::Plan) {
        self.window.set_title(Some(if name.is_empty() { "Git Atlas" } else { name }));
        self.status.set(plan);
    }

    fn say(&self, name: &str, text: &str) {
        self.headline(name, &status_line::plain(if name.is_empty() { "Git Atlas" } else { name }, text));
    }

    fn page(&self, content: Option<&impl IsA<gtk::Widget>>) {
        self.toggle.set_visible(false);
        self.details.set_visible(false);
        self.view.set_content(content);
    }

    pub fn empty(&self) {
        self.say("", "");
        let page = adw::StatusPage::builder()
            .icon_name("folder-symbolic")
            .title("Open a repository")
            .description("Choose a folder that holds a git repository, or start Git Atlas with its path.")
            .build();
        self.page(Some(&page));
    }

    pub fn reading(&self, name: &str) {
        self.say(name, "Reading");
        self.page(gtk::Widget::NONE);
    }

    pub fn set_page(&self, page: Page) {
        self.pages.set_visible_child_name(if page == Page::Graph { "graph" } else { "changes" });
        self.details.set_visible(page == Page::Graph && self.toggle.is_visible());
        self.sidebar.set_page(page);
        // Over the page, the sidebar has done its job once a page is chosen.
        if self.split.is_collapsed() {
            self.split.set_show_sidebar(false);
        }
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
        if self.view.content().as_ref() != Some(self.split.upcast_ref()) {
            self.view.set_content(Some(&self.split));
        }
        self.toggle.set_visible(true);
        self.details.set_visible(self.pages.visible_child_name().as_deref() == Some("graph"));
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
        let page = adw::StatusPage::builder()
            .icon_name("dialog-warning-symbolic")
            .title("Cannot open this folder")
            .description(glib::markup_escape_text(message))
            .build();
        self.page(Some(&page));
    }
}

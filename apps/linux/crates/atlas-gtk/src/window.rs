use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

use adw::prelude::*;
use gtk::{gio, glib};

mod keys;
mod view;

pub use view::{RepoView, name_of};

use crate::i18n::tr;
use crate::open::Ctx;
use crate::pane::Pane;
use crate::pulls::PullsPage;
use crate::remote_bar::RemoteBar;
use crate::session::should_forget;
use crate::sidebar::{Place, Sidebar};
use crate::status_line::{self, StatusLine};
use atlas_github::scopes::PullsScope;

// Only the last breakpoint whose condition holds applies, and they do not add up: each one repeats what the wider ones do. In order,
// from the widest: the inspector of a pull request covers its table instead of sitting beside it and starts hidden (the column of the
// selected commit does the same, in each repository's view, told by `set_narrow`); the end of the status line of the pull requests
// goes; the sidebar covers the page instead of sitting beside it; the status line of the repository drops the name and the fetch age, and Fetch, Pull and Push keep their icons and lose their words.
const NARROW: [&str; 4] = ["max-width: 1000px", "max-width: 900px", "max-width: 860px", "max-width: 820px"];

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    // Every window, so that a window can be found from the application's list of them.
    static ALL: RefCell<Vec<UiWeak>> = const { RefCell::new(Vec::new()) };
}

pub struct Parts {
    ctx: Ctx,
    id: u64,
    pub window: adw::ApplicationWindow,
    pub sidebar: Sidebar,
    pub pulls: PullsPage,
    // What the window shows: the repository views, the pull requests, and the page that stands in while no repository is open.
    pages: gtk::Stack,
    // The views of the repositories, one shown at a time.
    repos: gtk::Stack,
    // The status line of the repository and the one of the pull requests.
    title: gtk::Stack,
    status: StatusLine,
    // Fetch, Pull and Push, for the repository shown.
    remote: RemoteBar,
    split: adw::OverlaySplitView,
    details: gtk::ToggleButton,
    pane: Rc<Pane>,
    message: adw::StatusPage,
    place: Cell<Place>,
    name: RefCell<String>,
    toasts: adw::ToastOverlay,
    views: RefCell<Vec<RepoView>>,
    current: RefCell<Option<RepoView>>,
    // The one shown before, which takes its place if the shown one goes: a folder that did not open, or a repository taken out.
    before: RefCell<Option<RepoView>>,
    narrow: Cell<bool>,
}

/// One window: a header with the open button and a status line, a sidebar that lists the repositories it holds, and the page of the
/// one shown, or the pull requests, or the inbox.
#[derive(Clone)]
pub struct Ui(Rc<Parts>);

pub struct UiWeak(Weak<Parts>);

impl Clone for UiWeak {
    fn clone(&self) -> Self {
        UiWeak(self.0.clone())
    }
}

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
    pub fn new(ctx: &Ctx) -> Self {
        let status = StatusLine::new();
        let header = adw::HeaderBar::new();
        let open =
            gtk::Button::builder().icon_name("folder-open-symbolic").tooltip_text(tr("Open a repository")).build();
        let toggle = gtk::ToggleButton::builder()
            .icon_name("sidebar-show-symbolic")
            .tooltip_text(tr("Pull requests, inbox, repositories, pages, branches, remotes, tags and stashes"))
            .active(true)
            .build();
        header.pack_start(&open);
        header.pack_start(&toggle);
        let remote = RemoteBar::new();
        header.pack_start(remote.widget());
        let menu = gio::Menu::new();
        menu.append(Some(tr("New Window").as_str()), Some("app.new-window"));
        menu.append(Some(tr("Scan a Folder for Repositories…").as_str()), Some("win.scan-folder"));
        menu.append(Some(tr("Undo and Reflog…").as_str()), Some("win.undo-reflog"));
        menu.append(Some(tr("Lost and Found…").as_str()), Some("win.lost-found"));
        menu.append(Some(tr("Branch Health…").as_str()), Some("win.branch-health"));
        menu.append(Some(tr("Open a Pull Request…").as_str()), Some("win.open-pull-request"));
        menu.append(Some(tr("Release Notes…").as_str()), Some("win.release-notes"));
        menu.append(Some(tr("Account…").as_str()), Some("app.github-account"));
        let sso = gio::MenuItem::new(Some(tr("Authorize Token for SSO…").as_str()), Some("app.authorize-sso"));
        sso.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant()));
        menu.append_item(&sso);
        menu.append(Some(tr("Check for Updates…").as_str()), Some("app.check-updates"));
        menu.append(Some(tr("Report a Bug…").as_str()), Some("app.report-bug"));
        menu.append(Some(tr("Settings").as_str()), Some("app.settings"));
        menu.append(Some(tr("Welcome Guide").as_str()), Some("app.welcome"));
        menu.append(Some(tr("Keyboard Shortcuts").as_str()), Some("app.shortcuts"));
        menu.append(Some(tr("About Git Atlas").as_str()), Some("app.about"));
        menu.append(Some(tr("Quit").as_str()), Some("app.quit"));
        header.pack_end(
            &gtk::MenuButton::builder()
                .icon_name("open-menu-symbolic")
                .menu_model(&menu)
                .primary(true)
                .tooltip_text(tr("Main menu"))
                .build(),
        );
        let details = gtk::ToggleButton::builder()
            .icon_name("sidebar-show-right-symbolic")
            .tooltip_text(tr("Show or hide the commit details"))
            .visible(false)
            .build();
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.add_top_bar(&crate::restart::banner());
        view.add_top_bar(&crate::updates::banner());
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&view));
        let window = adw::ApplicationWindow::builder()
            .application(&ctx.app)
            .title("Git Atlas")
            .default_width(1180)
            .default_height(700)
            .content(&toasts)
            .build();

        let sidebar = Sidebar::new();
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
        let repos = gtk::Stack::builder().hhomogeneous(false).vhomogeneous(false).build();
        let message = adw::StatusPage::new();
        pages.add_named(&repos, Some("repos"));
        pages.add_named(pulls.widget(), Some("pulls"));
        pages.add_named(&message, Some("empty"));
        pages.set_visible_child_name("empty");
        let split = adw::OverlaySplitView::builder()
            .sidebar(sidebar.widget())
            .content(&pages)
            .min_sidebar_width(200.0)
            .max_sidebar_width(300.0)
            .build();
        view.set_content(Some(&split));
        toggle.bind_property("active", &split, "show-sidebar").bidirectional().sync_create().build();
        let pane = Pane::new(&details, "commit-details");
        let (inspector, tail) = pulls.narrow_parts();
        for (level, condition) in NARROW.iter().enumerate() {
            let Ok(condition) = adw::BreakpointCondition::parse(condition) else { continue };
            let breakpoint = adw::Breakpoint::new(condition);
            let fold = |widget: &gtk::Widget, property: &str, value: bool| {
                breakpoint.add_setter(widget, property, Some(&value.to_value()))
            };
            fold(inspector.upcast_ref(), "collapsed", true);
            fold(inspector.upcast_ref(), "show-sidebar", false);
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
                for word in remote.words() {
                    fold(word.upcast_ref(), "visible", false);
                }
            }
            window.add_breakpoint(breakpoint);
        }

        let ui = Ui(Rc::new(Parts {
            ctx: ctx.clone(),
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            window,
            sidebar,
            pulls,
            pages,
            repos,
            title,
            status,
            remote,
            split,
            details,
            pane,
            message,
            place: Cell::new(Place::Graph),
            name: RefCell::default(),
            toasts,
            views: RefCell::default(),
            current: RefCell::default(),
            before: RefCell::default(),
            narrow: Cell::new(false),
        }));
        // The widgets must not keep their own window alive, so their handlers hold it weakly. Something has to hold it
        // strongly, or a window nobody else keeps (an empty one, a failed read) loses its handlers at once: until it is destroyed.
        let keep = Rc::new(RefCell::new(Some(ui.clone())));
        ui.window.connect_destroy(move |_| drop(keep.borrow_mut().take()));
        ALL.with(|all| {
            let mut all = all.borrow_mut();
            all.retain(|known| known.upgrade().is_some());
            all.push(ui.downgrade());
        });
        ui.wire(&open);
        ui.empty();
        ui
    }

    fn wire(&self, open: &gtk::Button) {
        let ui = self;
        open.connect_clicked({
            let weak = ui.downgrade();
            move |_| {
                if let Some(ui) = weak.upgrade() {
                    crate::open::choose(&ui.ctx, &ui);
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
        // A press on a repository of the list shows it, on the page that was showing.
        ui.sidebar.connect_repo({
            let weak = ui.downgrade();
            move |path| {
                if let Some(ui) = weak.upgrade() {
                    ui.select(path);
                }
            }
        });
        ui.sidebar.connect_remove({
            let weak = ui.downgrade();
            move |path| {
                if let Some(ui) = weak.upgrade() {
                    crate::open::remove(&ui.ctx, &ui, path);
                }
            }
        });
        // A pressed ref or stash, and a branch put in focus, are for the repository that is shown.
        ui.sidebar.connect_reveal({
            let weak = ui.downgrade();
            move |hash| {
                if let Some(view) = weak.upgrade().and_then(|ui| ui.current()) {
                    crate::live::reveal_in(view.live_id(), hash);
                }
            }
        });
        ui.sidebar.connect_pick({
            let weak = ui.downgrade();
            move |pick| {
                if let Some(view) = weak.upgrade().and_then(|ui| ui.current()) {
                    crate::live::pick(view.live_id(), pick.clone());
                }
            }
        });
        ui.sidebar.connect_card({
            let weak = ui.downgrade();
            move |name| {
                let view = weak.upgrade().and_then(|ui| ui.current())?;
                crate::live::branch_card(view.live_id(), name)
            }
        });
        ui.sidebar.connect_focus({
            let weak = ui.downgrade();
            move |record| {
                if let Some(view) = weak.upgrade().and_then(|ui| ui.current()) {
                    view.focus_on(record);
                    crate::live::reveal_in(view.live_id(), &record.hash);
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
                        match (place, ui.current()) {
                            (Place::Inbox, _) => ui.pulls.focus_inbox(),
                            (Place::Compare, Some(view)) => {
                                crate::panels::focus_soon(Rc::new(move || view.compare.focus()))
                            }
                            (Place::Search, Some(view)) => {
                                crate::panels::focus_soon(Rc::new(move || view.search.focus()))
                            }
                            _ => {}
                        }
                    }
                })
                .build()
        };
        ui.window.add_action_entries([
            go("go-needs-you", Place::Pulls(PullsScope::NeedsYou)),
            go("go-inbox", Place::Inbox),
            go("go-graph", Place::Graph),
            go("go-changes", Place::Changes),
            go("go-compare", Place::Compare),
            go("go-search", Place::Search),
        ]);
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
        keys::register(ui);
        // The columns of the commits' details fold in a narrow window, whichever repository they belong to.
        ui.window.connect_current_breakpoint_notify({
            let weak = ui.downgrade();
            move |window| {
                if let Some(ui) = weak.upgrade() {
                    ui.set_narrow(window.current_breakpoint().is_some());
                }
            }
        });
        ui.window.connect_close_request({
            let weak = ui.downgrade();
            move |_| {
                if let Some(ui) = weak.upgrade() {
                    ui.closing();
                }
                glib::Propagation::Proceed
            }
        });
    }

    pub fn downgrade(&self) -> UiWeak {
        UiWeak(Rc::downgrade(&self.0))
    }

    pub fn same(&self, other: &Ui) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// The window object that shows `window`, if it is one of ours.
    pub fn of(window: &gtk::Window) -> Option<Ui> {
        ALL.with(|all| {
            all.borrow().iter().filter_map(UiWeak::upgrade).find(|ui| ui.window.upcast_ref::<gtk::Window>() == window)
        })
    }

    /// The window the user is in, else the one made last that is still open.
    pub fn active(app: &adw::Application) -> Option<Ui> {
        if let Some(ui) = app.active_window().and_then(|window| Ui::of(&window)) {
            return Some(ui);
        }
        let open = app.windows();
        ALL.with(|all| {
            all.borrow().iter().rev().filter_map(UiWeak::upgrade).find(|ui| open.contains(ui.window.upcast_ref()))
        })
    }

    pub fn views(&self) -> Vec<RepoView> {
        self.views.borrow().clone()
    }

    pub fn current(&self) -> Option<RepoView> {
        self.current.borrow().clone()
    }

    pub fn current_root(&self) -> Option<PathBuf> {
        self.current().map(|view| view.root())
    }

    pub fn view_of(&self, root: &Path) -> Option<RepoView> {
        self.views.borrow().iter().find(|view| view.root() == root).cloned()
    }

    fn is_current(&self, view: &RepoView) -> bool {
        self.current.borrow().as_ref().is_some_and(|current| current.same(view))
    }

    /// Adds a repository to the window and shows it. It is blank until it has been read.
    pub fn add_view(&self, root: &Path, cancel: atlas_core::CancelToken) -> RepoView {
        let view = RepoView::new(self, root, cancel);
        view.set_narrow(self.narrow.get());
        self.repos.add_child(view.widget());
        self.views.borrow_mut().push(view.clone());
        self.sidebar.add_repo(root, &view.name());
        self.set_current(&view);
        view
    }

    /// Takes a repository out of the window. The one next to it in the list is shown instead, and with none left the window asks for one.
    pub fn remove_view(&self, root: &Path) {
        let Some(view) = self.view_of(root) else { return };
        view.stop();
        let index = self.views.borrow().iter().position(|each| each.same(&view)).unwrap_or(0);
        self.views.borrow_mut().retain(|each| !each.same(&view));
        self.repos.remove(view.widget());
        self.sidebar.remove_repo(root);
        if self.before.borrow().as_ref().is_some_and(|before| before.same(&view)) {
            self.before.take();
        }
        if self.is_current(&view) {
            let views = self.views();
            let back = self.before.take().filter(|before| views.iter().any(|each| each.same(before)));
            match back.as_ref().or(views.get(index)).or(views.last()) {
                Some(next) => self.set_current(next),
                None => {
                    self.current.replace(None);
                    self.sync();
                }
            }
        }
    }

    /// The folder was inside a repository: the view and its row stand for the repository.
    pub fn rekey_view(&self, from: &Path, to: &Path) {
        let Some(view) = self.view_of(from) else { return };
        view.rekey(to.to_path_buf());
        self.sidebar.rekey_repo(from, to, &view.name());
        if self.is_current(&view) {
            self.sync();
        }
    }

    fn set_current(&self, view: &RepoView) {
        let held = |shown: &RepoView| self.views.borrow().iter().any(|each| each.same(shown));
        if let Some(shown) = self.current.replace(Some(view.clone())).filter(|shown| !shown.same(view) && held(shown)) {
            self.before.replace(Some(shown));
        }
        self.repos.set_visible_child(view.widget());
        self.pane.attach(view.graph.split());
        self.sidebar.choose_repo(Some(&view.root()));
        self.sync();
    }

    /// Shows a repository of the window. Leaving the pull requests or the inbox for it goes to its graph; a page of a repository stays.
    pub fn select(&self, root: &Path) -> bool {
        let Some(view) = self.view_of(root) else { return false };
        if !self.is_current(&view) {
            self.set_current(&view);
        }
        let place = if self.place.get().is_git() { self.place.get() } else { Place::Graph };
        self.go(place);
        self.save_session();
        true
    }

    /// The next repository of the list, or the one before it: `step` is one or minus one, and the list goes round.
    pub fn select_step(&self, step: isize) {
        let views = self.views();
        let Some(at) = views.iter().position(|view| self.is_current(view)) else { return };
        let next = (at as isize + step).rem_euclid(views.len() as isize) as usize;
        if next != at {
            self.select(&views[next].root());
        }
    }

    pub fn save_session(&self) {
        self.ctx.session.save(&self.ctx.registry.groups());
    }

    // The window is closed: what git is doing for its repositories stops, and the file keeps them for the next start unless another
    // window is open to carry on.
    fn closing(&self) {
        for view in self.views() {
            view.stop();
        }
        let (registry, session) = (&self.ctx.registry, &self.ctx.session);
        let forget = should_forget(session.quitting(), registry.others(self, &self.ctx.app.windows()));
        // A closed window is not a window that shows its repositories: with the app kept running, the next open must make a new one.
        registry.clear(self);
        if forget {
            session.save(&registry.groups());
        }
    }

    /// A repository has just been read and is the one shown on the graph: the keyboard goes to its commits, not to the sidebar where
    /// a window starts out.
    pub fn focus_graph(&self, view: &RepoView) {
        if self.is_current(view) && self.place.get() == Place::Graph {
            let view = view.clone();
            glib::idle_add_local_once(move || view.table.focus());
        }
    }

    /// A narrow window folds the commit details of each repository; a wide one gives them back.
    fn set_narrow(&self, narrow: bool) {
        self.narrow.set(narrow);
        for view in self.views() {
            view.set_narrow(narrow);
        }
    }

    /// A repository of the window changed what it shows: its row follows, and the window follows if it is the one shown.
    fn view_changed(&self, view: &RepoView) {
        self.sidebar.set_repo_count(&view.root(), view.count());
        if self.is_current(view) {
            self.sync();
        }
    }

    // The window's own parts follow the repository shown: the status line, the title, the pages and branches in the sidebar.
    fn sync(&self) {
        match self.current() {
            Some(view) => {
                self.status.set(&view.plan());
                self.name.replace(view.name());
                self.sidebar.set_git(view.loaded());
                match view.refs().filter(|_| view.loaded()) {
                    Some(refs) => {
                        self.sidebar.set_marks(&view.branch_filter(), &view.pins());
                        self.sidebar.set(&refs);
                        self.sidebar.set_change_count(view.count());
                    }
                    None => {
                        self.sidebar.clear_refs();
                        self.sidebar.set_change_count(0);
                    }
                }
            }
            None => {
                self.status.set(&status_line::plain("Git Atlas", ""));
                self.name.replace(String::new());
                self.sidebar.set_git(false);
                self.sidebar.clear_refs();
                self.sidebar.set_change_count(0);
                self.sidebar.choose_repo(None);
            }
        }
        self.arrange();
    }

    // The window's title is the repository's name, or the page of the pull requests that shows.
    fn retitle(&self) {
        let name = self.name.borrow();
        let title = match self.place.get() {
            Place::Pulls(_) => tr("Pull requests"),
            Place::Inbox => tr("Inbox"),
            Place::Graph | Place::Changes | Place::Compare | Place::Search if name.is_empty() => {
                "Git Atlas".to_string()
            }
            Place::Graph | Place::Changes | Place::Compare | Place::Search => name.clone(),
        };
        self.window.set_title(Some(&title));
    }

    /// Puts on screen what the place and the repository call for: a page of the repository once one is shown, else the message; the pull
    /// requests need no repository.
    fn arrange(&self) {
        let place = self.place.get();
        let current = self.current();
        let git = place.is_git();
        self.pages.set_visible_child_name(match (git, current.is_some()) {
            (false, _) => "pulls",
            (true, true) => "repos",
            (true, false) => "empty",
        });
        if let Some(view) = &current {
            self.repos.set_visible_child(view.widget());
            view.arrange(place);
        }
        self.title.set_visible_child_name(if git { "repo" } else { "pulls" });
        self.remote.set(current.as_ref().filter(|view| git && view.loaded()).map(|view| view.remote_state()));
        self.details.set_visible(place == Place::Graph && current.is_some_and(|view| view.loaded()));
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

    fn message(&self, icon: &str, title: &str, description: &str) {
        self.message.set_icon_name(Some(icon));
        self.message.set_title(title);
        self.message.set_description(Some(description));
    }

    /// The window holds no repository: it asks for one.
    pub fn empty(&self) {
        self.message(
            "folder-symbolic",
            &tr("Open a repository"),
            &tr("Choose a folder that holds a git repository, or start Git Atlas with its path."),
        );
        self.sync();
    }

    /// A folder could not be opened and the window holds nothing else.
    pub fn fail(&self, name: &str, message: &str) {
        self.message("dialog-warning-symbolic", &tr("Cannot open this folder"), &glib::markup_escape_text(message));
        self.sync();
        self.status.set(&status_line::plain(name, ""));
    }

    pub fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }

    /// A toast with a button that opens a page on the host.
    pub fn toast_with_link(&self, text: &str, button: &str, url: &str) {
        let toast = adw::Toast::builder().title(text).button_label(button).build();
        let url = url.to_string();
        toast.connect_button_clicked(move |_| crate::github::open_uri(&url));
        self.toasts.add_toast(toast);
    }
}

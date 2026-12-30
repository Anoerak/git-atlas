//! The sidebar: the pull request lists and the inbox, the repositories that are open, the pages of the one shown, and its branches,
//! remotes, tags and stashes, as in the macOS sidebar. Pressing a ref shows its commit in the graph, and a right click on a branch
//! offers to keep it in focus; a right click on a repository offers to take it out of the list.

mod pin_menu;
mod ref_menu;
mod rows;
mod stash_menu;
mod tree;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use atlas_core::graph_filter::BranchFilter;
use atlas_core::pins::{Pin, is_branch_visible};
use atlas_core::stash::StashRecord;
use atlas_core::{RefKind, RefRecord, RefsData};
use atlas_github::scopes::PullsScope;

use crate::i18n::{tr, tr_f, tr_nf};
use crate::icons;
use crate::menu;
use crate::pick::Pick;
use gtk::glib;
use gtk::pango;
use gtk::prelude::*;

type Callback<T> = Rc<RefCell<Option<Box<dyn Fn(&T)>>>>;

type CardSource = crate::hover::Cards;

/// What a repository window shows: a page of the repository, one of the pull request lists, or the inbox.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Graph,
    Changes,
    Compare,
    Search,
    Pulls(PullsScope),
    Inbox,
}

// The rows of the first list, top down: the four pull request lists, then the inbox. The pages of the repository are a list of two.
const INBOX_ROW: i32 = PullsScope::ALL.len() as i32;

impl Place {
    // The row a place has in the first list, when it is one of its places.
    fn top_row(self) -> Option<i32> {
        match self {
            Place::Pulls(scope) => Some(PullsScope::ALL.iter().position(|each| *each == scope).unwrap_or(0) as i32),
            Place::Inbox => Some(INBOX_ROW),
            Place::Graph | Place::Changes | Place::Compare | Place::Search => None,
        }
    }

    fn git_row(self) -> Option<i32> {
        match self {
            Place::Graph => Some(0),
            Place::Changes => Some(1),
            Place::Compare => Some(2),
            Place::Search => Some(3),
            Place::Pulls(_) | Place::Inbox => None,
        }
    }

    // The place a row of the second list stands for.
    fn at_git(row: i32) -> Self {
        match row {
            0 => Place::Graph,
            1 => Place::Changes,
            2 => Place::Compare,
            _ => Place::Search,
        }
    }

    fn at_top(row: i32) -> Option<Self> {
        match row {
            0..INBOX_ROW => PullsScope::ALL.get(row as usize).map(|scope| Place::Pulls(*scope)),
            INBOX_ROW => Some(Place::Inbox),
            _ => None,
        }
    }

    pub fn is_git(self) -> bool {
        matches!(self, Place::Graph | Place::Changes | Place::Compare | Place::Search)
    }
}

// What a row does when it is pressed.
enum Action {
    Reveal(String),
    // A folder of a tree of names: pressing it opens or closes it. The text is the key its state is kept under.
    Fold(String),
    None,
}

// One row of a section: what it shows, what pressing it does, for a branch the record a right click can focus on, and for a row in a
// tree the keys of the folders above it and, for a folder, its arrow.
struct Entry {
    content: gtk::Box,
    action: Action,
    record: Option<RefRecord>,
    // A stash row carries its record for its own menu, and a pin its own.
    stash: Option<StashRecord>,
    pin: Option<Pin>,
    above: Vec<String>,
    arrow: Option<gtk::Image>,
}

impl Entry {
    fn plain(content: gtk::Box, action: Action, record: Option<RefRecord>) -> Self {
        Self { content, action, record, stash: None, pin: None, above: Vec::new(), arrow: None }
    }
}

// The rows of one section as they were made, to open and close its folders in place: the keyboard stays where it was.
struct Fold {
    rows: Vec<FoldRow>,
    state: Rc<RefCell<HashMap<String, bool>>>,
}

struct FoldRow {
    row: gtk::ListBoxRow,
    above: Vec<String>,
    key: Option<String>,
    arrow: Option<gtk::Image>,
}

impl Fold {
    fn is_open(&self, key: &str) -> bool {
        self.state.borrow().get(key).copied().unwrap_or(true)
    }

    // A row shows while every folder above it is open.
    fn show(&self) {
        for each in &self.rows {
            each.row.set_visible(each.above.iter().all(|key| self.is_open(key)));
        }
    }

    fn set(&self, key: &str, open: bool) {
        self.state.borrow_mut().insert(key.to_string(), open);
        for each in self.rows.iter().filter(|each| each.key.as_deref() == Some(key)) {
            if let Some(arrow) = &each.arrow {
                arrow.set_icon_name(Some(if open { "pan-down-symbolic" } else { "pan-end-symbolic" }));
            }
        }
        self.show();
    }

    // Left closes the folder the row is, or goes to the folder it is in; Right opens a closed folder. True when the key was used.
    fn arrow_key(&self, index: usize, left: bool) -> bool {
        let Some(each) = self.rows.get(index) else { return false };
        match (&each.key, left) {
            (Some(key), true) if self.is_open(key) => self.set(key, false),
            (Some(key), false) if !self.is_open(key) => self.set(key, true),
            (_, true) => {
                let Some(parent) = each.above.last() else { return false };
                match self.rows.iter().find(|other| other.key.as_ref() == Some(parent)) {
                    Some(other) => {
                        other.row.grab_focus();
                    }
                    None => return false,
                }
            }
            _ => return false,
        }
        true
    }
}

// A repository of the list: the row, its name and the count of its changes.
struct RepoRow {
    path: PathBuf,
    row: gtk::ListBoxRow,
    name: gtk::Label,
    badge: gtk::Label,
}

// What the Branches heading needs to offer the switch: how many branches are merged into the main branch (its name is `base`), and
// whether they are left out now.
struct Merged {
    count: usize,
    hiding: bool,
    base: String,
}

// What the repository shown keeps apart from git: the commits set aside, and the branches the graph draws.
#[derive(Default, PartialEq)]
struct Marks {
    filter: BranchFilter,
    pins: Vec<Pin>,
}

#[derive(Clone)]
pub struct Sidebar {
    widget: gtk::Widget,
    // The pull request lists and the inbox, the repositories, and the pages of the repository shown: a list each, so that one row of
    // each can be marked at once, as the macOS sidebar marks the repository and its page together.
    top: gtk::ListBox,
    repos: gtk::ListBox,
    git_list: gtk::ListBox,
    repo_rows: Rc<RefCell<Vec<RepoRow>>>,
    chosen: Rc<RefCell<Option<PathBuf>>>,
    pick: Callback<Path>,
    remove: Callback<Path>,
    changes_badge: gtk::Label,
    pulls_badges: Vec<gtk::Label>,
    inbox_badge: gtk::Label,
    // The place that is marked, and whether the pages of a repository are there to be marked.
    place: Rc<Cell<Place>>,
    git: Rc<Cell<bool>>,
    go: Callback<Place>,
    content: gtk::Box,
    shown: Rc<RefCell<Option<RefsData>>>,
    // Which sections are open, kept across refreshes. Branches, remotes and stashes start open, tags closed, as on macOS.
    open: Rc<RefCell<HashMap<String, bool>>>,
    reveal: Callback<str>,
    focus: Callback<RefRecord>,
    chose: Callback<Pick>,
    card: CardSource,
    linked: Linked,
    marks: Rc<RefCell<Marks>>,
}

fn badge() -> gtk::Label {
    gtk::Label::builder().css_classes(["changes-badge"]).visible(false).build()
}

// The name of a group of rows, in the style of the section titles of the refs below.
fn caption(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .margin_start(12)
        .margin_top(10)
        .margin_bottom(2)
        .css_classes(["sidebar-title"])
        .build()
}

fn nav_row(title: &str, icon: Option<&str>, badge: Option<&gtk::Label>) -> gtk::ListBoxRow {
    let row = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).css_classes(["sidebar-row"]).build();
    // The lists have no icon yet; an empty cell of the same width keeps the titles in line with the pages of the repository.
    match icon {
        Some(icon) => {
            let image = icons::image(icon, 14);
            image.set_width_request(16);
            image.add_css_class("row-icon");
            row.append(&image);
        }
        None => row.append(&gtk::Box::builder().width_request(16).build()),
    }
    row.append(&gtk::Label::builder().label(title).xalign(0.0).hexpand(true).build());
    if let Some(badge) = badge {
        row.append(badge);
    }
    gtk::ListBoxRow::builder().child(&row).build()
}

fn list() -> gtk::ListBox {
    gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).css_classes(["navigation-sidebar"]).build()
}

// The first list: the pull request lists and the inbox, with their counts.
fn top_list() -> (gtk::ListBox, Vec<gtk::Label>, gtk::Label) {
    let top = list();
    top.set_margin_top(4);
    let pulls: Vec<gtk::Label> = PullsScope::ALL.iter().map(|_| badge()).collect();
    for (scope, badge) in PullsScope::ALL.iter().zip(&pulls) {
        top.append(&nav_row(&tr(scope.title()), None, Some(badge)));
    }
    let inbox = badge();
    top.append(&nav_row(&tr("Inbox"), None, Some(&inbox)));
    top.set_header_func(|row, _| {
        let title = match row.index() {
            0 => Some(tr("Pull requests")),
            INBOX_ROW => Some(tr("Inbox")),
            _ => None,
        };
        row.set_header(title.map(|title| caption(&title)).as_ref());
    });
    (top, pulls, inbox)
}

// The pages of the repository, with the count of changes on the Changes row.
fn git_pages() -> (gtk::ListBox, gtk::Label) {
    let git = list();
    let changes = badge();
    git.append(&nav_row(&tr("Graph"), Some(icons::BRANCH), None));
    git.append(&nav_row(&tr("Changes"), Some(icons::CHANGES), Some(&changes)));
    git.append(&nav_row(&tr("Compare"), Some(icons::COMPARE), None));
    git.append(&nav_row(&tr("Search"), Some("system-search-symbolic"), None));
    git.set_header_func(|row, _| row.set_header((row.index() == 0).then(|| caption("Git")).as_ref()));
    (git, changes)
}

fn repo_row(path: &Path, name: &str) -> RepoRow {
    let line = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).css_classes(["sidebar-row"]).build();
    line.append(
        &gtk::Image::builder()
            .icon_name("folder-symbolic")
            .pixel_size(14)
            .width_request(16)
            .css_classes(["row-icon"])
            .build(),
    );
    let label =
        gtk::Label::builder().label(name).xalign(0.0).hexpand(true).ellipsize(pango::EllipsizeMode::End).build();
    line.append(&label);
    let count = badge();
    line.append(&count);
    let row = gtk::ListBoxRow::builder().child(&line).tooltip_text(path.display().to_string()).build();
    RepoRow { path: path.to_path_buf(), row, name: label, badge: count }
}

fn count_on(badge: &gtk::Label, count: usize) {
    badge.set_label(&count.to_string());
    badge.set_visible(count > 0);
}

fn call<T: ?Sized>(callback: &Callback<T>, value: &T) {
    if let Some(f) = callback.borrow().as_ref() {
        f(value);
    }
}

// The lists are one column to the eye: Up from the first row of a list goes to the last row of the list above, Down from the last
// goes to the first of the one below. A list that is hidden or empty is passed over. The lists of branches, remotes and tags are
// added as they are made and taken off when they are drawn again.
type Linked = Rc<RefCell<Vec<gtk::ListBox>>>;

// The lists that never change: the pull request lists, the repositories and the pages of the repository.
const FIXED_LISTS: usize = 3;

fn visible_rows(list: &gtk::ListBox) -> Vec<gtk::ListBoxRow> {
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(row) = list.row_at_index(index) {
        if row.is_visible() && row.is_focusable() {
            found.push(row);
        }
        index += 1;
    }
    found
}

fn link_list(list: &gtk::ListBox, linked: &Linked) {
    linked.borrow_mut().push(list.clone());
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
        let (linked, list) = (linked.clone(), list.clone());
        move |_, key, _, state| {
            let down = match key {
                gtk::gdk::Key::Down => true,
                gtk::gdk::Key::Up => false,
                _ => return glib::Propagation::Proceed,
            };
            if state.intersects(
                gtk::gdk::ModifierType::CONTROL_MASK
                    | gtk::gdk::ModifierType::ALT_MASK
                    | gtk::gdk::ModifierType::SHIFT_MASK,
            ) {
                return glib::Propagation::Proceed;
            }
            let own = visible_rows(&list);
            let Some(focused) = list.focus_child() else { return glib::Propagation::Proceed };
            let edge = if down { own.last() } else { own.first() };
            if edge.map(|row| row.upcast_ref::<gtk::Widget>()) != Some(&focused) {
                return glib::Propagation::Proceed;
            }
            let all = linked.borrow();
            let Some(at) = all.iter().position(|each| *each == list) else { return glib::Propagation::Proceed };
            let others: Vec<&gtk::ListBox> =
                if down { all[at + 1..].iter().collect() } else { all[..at].iter().rev().collect() };
            for other in others.into_iter().filter(|other| other.is_visible()) {
                let rows = visible_rows(other);
                if let Some(row) = if down { rows.first() } else { rows.last() } {
                    row.grab_focus();
                    return glib::Propagation::Stop;
                }
            }
            glib::Propagation::Proceed
        }
    });
    list.add_controller(keys);
}

impl Sidebar {
    pub fn new() -> Self {
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(4)
            .margin_top(8)
            .margin_bottom(12)
            .build();
        let (top, pulls_badges, inbox_badge) = top_list();
        let (git_list, changes_badge) = git_pages();
        let repos = list();
        repos.set_visible(false);
        repos.set_header_func(|row, _| {
            row.set_header((row.index() == 0).then(|| caption(&tr("Repositories"))).as_ref())
        });
        // One column for all of it, so that a long list of repositories scrolls with the branches under it.
        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        for part in [top.upcast_ref::<gtk::Widget>(), repos.upcast_ref(), git_list.upcast_ref(), content.upcast_ref()] {
            column.append(part);
        }
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&column)
            .build();
        scroller.add_css_class("refs-pane");
        let sidebar = Sidebar {
            widget: scroller.upcast(),
            top,
            repos,
            git_list,
            repo_rows: Rc::default(),
            chosen: Rc::default(),
            pick: Rc::default(),
            remove: Rc::default(),
            changes_badge,
            pulls_badges,
            inbox_badge,
            place: Rc::new(Cell::new(Place::Graph)),
            git: Rc::new(Cell::new(false)),
            go: Rc::default(),
            content,
            shown: Rc::default(),
            open: Rc::default(),
            reveal: Rc::default(),
            focus: Rc::default(),
            chose: Rc::default(),
            card: Rc::default(),
            linked: Rc::default(),
            marks: Rc::default(),
        };
        // A press, or Return on a row. The mark alone is not a choice: the list marks the first row when it takes the focus.
        sidebar.top.connect_row_activated({
            let go = sidebar.go.clone();
            move |_, row| {
                if let Some(place) = Place::at_top(row.index()) {
                    call(&go, &place);
                }
            }
        });
        sidebar.git_list.connect_row_activated({
            let go = sidebar.go.clone();
            move |_, row| call(&go, &Place::at_git(row.index()))
        });
        sidebar.repos.connect_row_activated({
            let (rows, pick) = (sidebar.repo_rows.clone(), sidebar.pick.clone());
            move |_, row| {
                let path = usize::try_from(row.index())
                    .ok()
                    .and_then(|index| rows.borrow().get(index).map(|entry| entry.path.clone()));
                if let Some(path) = path {
                    call(&pick, path.as_path());
                }
            }
        });
        for list in [&sidebar.top, &sidebar.repos, &sidebar.git_list] {
            link_list(list, &sidebar.linked);
        }
        // The branches follow the choice to leave out the merged ones, which another window can change too.
        let settings = crate::settings::shared();
        let ids = [
            settings.connect_hide_merged_notify({
                let sidebar = sidebar.clone();
                move |_| sidebar.again()
            }),
            settings.connect_flat_branches_notify({
                let sidebar = sidebar.clone();
                move |_| sidebar.again()
            }),
        ];
        let ids = Cell::new(Some(ids));
        sidebar.widget.connect_destroy(move |_| {
            for id in ids.take().into_iter().flatten() {
                crate::settings::shared().disconnect(id);
            }
        });
        sidebar
    }

    // The refs shown are drawn again with the setting as it is now.
    fn again(&self) {
        let shown = self.shown.borrow().clone();
        if let Some(refs) = shown {
            self.render(&refs);
        }
    }

    /// Called when a row is pressed or activated with the keyboard.
    pub fn connect_place(&self, f: impl Fn(&Place) + 'static) {
        *self.go.borrow_mut() = Some(Box::new(f));
    }

    /// Marks the place that is shown. Pressing a row calls `connect_place`; this does not. Without a repository the pages of it are
    /// not there, and nothing is marked for them.
    pub fn set_place(&self, place: Place) {
        self.place.set(place);
        self.mark();
    }

    /// Shows or hides the pages of the repository, which only a window that holds one has read has.
    pub fn set_git(&self, shown: bool) {
        self.git.set(shown);
        self.git_list.set_visible(shown);
        self.mark();
    }

    // Each list marks its own row: the place in the list it belongs to, and the repository while a page of it shows.
    fn mark(&self) {
        let place = self.place.get();
        match place.top_row().and_then(|index| self.top.row_at_index(index)) {
            Some(row) => self.top.select_row(Some(&row)),
            None => self.top.unselect_all(),
        }
        match place.git_row().and_then(|index| self.git_list.row_at_index(index)) {
            Some(row) if self.git.get() => self.git_list.select_row(Some(&row)),
            _ => self.git_list.unselect_all(),
        }
        let chosen = self.chosen.borrow();
        let row = chosen.as_deref().filter(|_| place.is_git()).and_then(|path| {
            self.repo_rows.borrow().iter().find(|entry| entry.path == path).map(|entry| entry.row.clone())
        });
        match row {
            Some(row) => self.repos.select_row(Some(&row)),
            None => self.repos.unselect_all(),
        }
    }

    /// Called with the folder of a repository that is pressed or activated with the keyboard.
    pub fn connect_repo(&self, f: impl Fn(&Path) + 'static) {
        *self.pick.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the folder of a repository the user asked to take out of the list.
    pub fn connect_remove(&self, f: impl Fn(&Path) + 'static) {
        *self.remove.borrow_mut() = Some(Box::new(f));
    }

    pub fn add_repo(&self, path: &Path, name: &str) {
        let made = repo_row(path, name);
        self.repo_menu(&made.row);
        self.repos.append(&made.row);
        self.repo_rows.borrow_mut().push(made);
        self.repos.set_visible(true);
    }

    pub fn remove_repo(&self, path: &Path) {
        let gone = {
            let mut rows = self.repo_rows.borrow_mut();
            rows.iter().position(|entry| entry.path == path).map(|at| rows.remove(at))
        };
        if let Some(gone) = gone {
            self.repos.remove(&gone.row);
        }
        self.repos.set_visible(!self.repo_rows.borrow().is_empty());
        if self.chosen.borrow().as_deref() == Some(path) {
            self.chosen.replace(None);
        }
        self.mark();
    }

    /// The folder turned out to be inside a repository: the row stands for that repository now.
    pub fn rekey_repo(&self, from: &Path, to: &Path, name: &str) {
        if let Some(entry) = self.repo_rows.borrow_mut().iter_mut().find(|entry| entry.path == from) {
            entry.path = to.to_path_buf();
            entry.name.set_label(name);
            entry.row.set_tooltip_text(Some(&to.display().to_string()));
        }
        if self.chosen.borrow().as_deref() == Some(from) {
            self.chosen.replace(Some(to.to_path_buf()));
        }
    }

    pub fn set_repo_count(&self, path: &Path, count: usize) {
        if let Some(entry) = self.repo_rows.borrow().iter().find(|entry| entry.path == path) {
            count_on(&entry.badge, count);
        }
    }

    /// Marks the repository that is shown. Pressing a row calls `connect_repo`; this does not.
    pub fn choose_repo(&self, path: Option<&Path>) {
        self.chosen.replace(path.map(Path::to_path_buf));
        self.mark();
    }

    // A right click on a repository, or the menu key on its row, offers to take it out of the list. The row is looked up when the
    // menu opens: the folder can have been replaced by the repository's own since the row was made.
    fn repo_menu(&self, row: &gtk::ListBoxRow) {
        let (rows, remove) = (self.repo_rows.clone(), self.remove.clone());
        let offer = move |row: &gtk::ListBoxRow, at: gtk::gdk::Rectangle| {
            let Some(path) = rows.borrow().iter().find(|entry| entry.row == *row).map(|entry| entry.path.clone())
            else {
                return;
            };
            let item = gtk::Button::builder().label(tr("Remove from Git Atlas")).css_classes(["flat"]).build();
            let popover = gtk::Popover::builder().child(&item).has_arrow(false).build();
            popover.set_parent(row);
            popover.set_pointing_to(Some(&at));
            item.connect_clicked({
                let (popover, remove) = (popover.clone(), remove.clone());
                move |_| {
                    popover.popdown();
                    // The row may go with the call: the menu must not be left on it.
                    popover.unparent();
                    call(&remove, path.as_path());
                }
            });
            // The path in the row's tooltip would cover the menu.
            row.set_has_tooltip(false);
            popover.connect_closed({
                let row = row.downgrade();
                move |popover| {
                    if let Some(row) = row.upgrade() {
                        row.set_has_tooltip(true);
                    }
                    let popover = popover.clone();
                    glib::idle_add_local_once(move || popover.unparent());
                }
            });
            popover.popup();
            item.grab_focus();
        };
        let offer = Rc::new(offer);
        let click = gtk::GestureClick::builder().button(3).build();
        click.connect_pressed({
            let (row, offer) = (row.downgrade(), offer.clone());
            move |_, _, x, y| {
                if let Some(row) = row.upgrade() {
                    offer(&row, gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1));
                }
            }
        });
        row.add_controller(click);
        let keys = gtk::ShortcutController::new();
        // Delete offers the same thing as the menu key: the button that takes it out is what has the keyboard, so Return confirms.
        let trigger = gtk::ShortcutTrigger::parse_string("Menu|<Shift>F10|Delete");
        let action = gtk::CallbackAction::new({
            let (row, offer) = (row.downgrade(), offer.clone());
            move |_, _| {
                let Some(row) = row.upgrade() else { return glib::Propagation::Proceed };
                // Below the whole row, so that the row stays in view.
                offer(&row, gtk::gdk::Rectangle::new(0, 0, row.width(), row.height()));
                glib::Propagation::Stop
            }
        });
        keys.add_shortcut(gtk::Shortcut::new(trigger, Some(action)));
        row.add_controller(keys);
    }

    pub fn set_change_count(&self, count: usize) {
        count_on(&self.changes_badge, count);
    }

    /// Takes the branches, remotes, tags and stashes off the sidebar: the repository shown has none to list yet.
    pub fn clear_refs(&self) {
        if self.shown.borrow().is_none() {
            return;
        }
        while let Some(child) = self.content.first_child() {
            self.content.remove(&child);
        }
        self.linked.borrow_mut().truncate(FIXED_LISTS);
        self.shown.replace(None);
    }

    /// The count of one pull request list. A count of nothing shows no badge, as in the macOS sidebar.
    pub fn set_pulls(&self, scope: PullsScope, count: usize) {
        if let Some(badge) =
            PullsScope::ALL.iter().position(|each| *each == scope).and_then(|index| self.pulls_badges.get(index))
        {
            count_on(badge, count);
        }
    }

    pub fn set_unread(&self, count: usize) {
        count_on(&self.inbox_badge, count);
    }

    /// Puts the keyboard on the row of the page that shows, else on the first list.
    pub fn focus(&self) -> bool {
        for list in [&self.top, &self.git_list, &self.repos] {
            if let Some(row) = list.selected_row() {
                return row.grab_focus();
            }
        }
        self.top.grab_focus()
    }

    pub fn widget(&self) -> &gtk::Widget {
        &self.widget
    }

    /// Called with the hash of the commit a pressed row stands for.
    pub fn connect_reveal(&self, f: impl Fn(&str) + 'static) {
        *self.reveal.borrow_mut() = Some(Box::new(f));
    }

    /// Called with what the user chose in the menu of a branch, a remote branch or a tag.
    pub fn connect_pick(&self, f: impl Fn(&Pick) + 'static) {
        *self.chose.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the name of a branch whose card is to rise; gives the card.
    pub fn connect_card(&self, f: impl Fn(&str) -> Option<gtk::Widget> + 'static) {
        *self.card.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the branch a user asked to keep in focus.
    pub fn connect_focus(&self, f: impl Fn(&RefRecord) + 'static) {
        *self.focus.borrow_mut() = Some(Box::new(f));
    }

    pub fn set(&self, refs: &RefsData) {
        if self.shown.borrow().as_ref() == Some(refs) {
            return;
        }
        self.render(refs);
    }

    /// The commits set aside and the branches the graph draws, for the repository shown. The rows are drawn again when they changed.
    pub fn set_marks(&self, filter: &BranchFilter, pins: &[Pin]) {
        let marks = Marks { filter: filter.clone(), pins: pins.to_vec() };
        if *self.marks.borrow() == marks {
            return;
        }
        self.marks.replace(marks);
        self.again();
    }

    fn render(&self, refs: &RefsData) {
        while let Some(child) = self.content.first_child() {
            self.content.remove(&child);
        }
        self.linked.borrow_mut().truncate(FIXED_LISTS);
        let mut branches: Vec<&RefRecord> = refs.branches.iter().collect();
        // The branches merged into the main branch can be left out. The one checked out is never merged, and never left out.
        let merged = branches.iter().filter(|record| record.merged && !record.current).count();
        let hiding = crate::settings::shared().hide_merged();
        branches.retain(|record| !(hiding && record.merged && !record.current));
        let names: Vec<String> = branches.iter().map(|record| record.name.clone()).collect();
        let pins = self.marks.borrow().pins.clone();
        if !pins.is_empty() {
            let entries = pins
                .iter()
                .map(|pin| Entry {
                    pin: Some(pin.clone()),
                    ..Entry::plain(rows::pin_row(pin), Action::Reveal(pin.hash.clone()), None)
                })
                .collect();
            self.section("pinned", &tr("Pinned"), true, entries, None);
        }
        self.section(
            "branches",
            &tr("Branches"),
            true,
            self.tree("branches", &branches, &names, 0),
            Some(Merged { count: merged, hiding, base: refs.merged_base.clone().unwrap_or_default() }),
        );
        if !refs.remote_names.is_empty() {
            let mut entries = Vec::new();
            for remote in &refs.remote_names {
                entries.push(Entry::plain(rows::remote_row(remote), Action::None, None));
                let here: Vec<&RefRecord> =
                    refs.remotes.iter().filter(|record| record.remote.as_deref() == Some(remote)).collect();
                // The remote's own name is the top of its tree, so the names below it start after it.
                let names: Vec<String> = here
                    .iter()
                    .map(|record| {
                        record
                            .name
                            .strip_prefix(remote.as_str())
                            .and_then(|rest| rest.strip_prefix('/'))
                            .unwrap_or(&record.name)
                            .to_string()
                    })
                    .collect();
                entries.extend(self.tree(&format!("remotes/{remote}"), &here, &names, 1));
            }
            self.section("remotes", &tr("Remotes"), true, entries, None);
        }
        if !refs.tags.is_empty() {
            let tags: Vec<&RefRecord> = refs.tags.iter().collect();
            let names: Vec<String> = tags.iter().map(|record| record.name.clone()).collect();
            self.section("tags", &tr("Tags"), false, self.tree("tags", &tags, &names, 0), None);
        }
        if !refs.stashes.is_empty() {
            self.section(
                "stashes",
                &tr("Stashes"),
                true,
                refs.stashes
                    .iter()
                    .map(|stash| Entry {
                        stash: Some(stash.clone()),
                        ..Entry::plain(rows::stash_row(stash), Action::Reveal(stash.base.clone()), None)
                    })
                    .collect(),
                None,
            );
        }
        self.shown.replace(Some(refs.clone()));
    }

    // The rows of a tree of refs. `names` are the names to cut at their slashes, one for each record, and `depth` how far in the top of
    // the tree sits. `scope` keys the state of its folders, which are open until the user closes them and stay as they were left.
    fn tree(&self, scope: &str, records: &[&RefRecord], names: &[String], depth: usize) -> Vec<Entry> {
        let shown: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut above: Vec<String> = Vec::new();
        let mut entries = Vec::new();
        let lines =
            if crate::settings::shared().flat_branches() { tree::flat_lines(&shown) } else { tree::lines(&shown) };
        for line in lines {
            above.truncate(line.depth);
            let indent = (depth + line.depth) as i32 * rows::INDENT;
            match line.item {
                tree::Item::Folder { path, name, leaves } => {
                    let key = format!("{scope}/{path}");
                    let open = self.open.borrow().get(&key).copied().unwrap_or(true);
                    let inside = format!("{path}/");
                    let holds_current =
                        records.iter().zip(names).any(|(record, each)| record.current && each.starts_with(&inside));
                    let (content, arrow) = rows::folder_row(&name, &path, indent, leaves, open, holds_current);
                    entries.push(Entry {
                        content,
                        action: Action::Fold(key.clone()),
                        record: None,
                        stash: None,
                        pin: None,
                        above: above.clone(),
                        arrow: Some(arrow),
                    });
                    above.push(key);
                }
                tree::Item::Leaf { index, name } => {
                    let record = records[index];
                    let content = rows::ref_row(record, &name, indent);
                    // The eye: a tag is not drawn as a line of the graph, so it has none.
                    if record.kind != RefKind::Tag {
                        let visible = is_branch_visible(&self.marks.borrow().filter, &record.name);
                        if !visible {
                            content.add_css_class("branch-hidden");
                        }
                        let (chose, branch) = (self.chose.clone(), record.name.clone());
                        content.append(&rows::eye(visible, move || {
                            call(&chose, &Pick::ToggleBranch { name: branch.clone() })
                        }));
                    }
                    entries.push(Entry {
                        content,
                        action: Action::Reveal(record.hash.clone()),
                        record: Some(record.clone()),
                        stash: None,
                        pin: None,
                        above: above.clone(),
                        arrow: None,
                    });
                }
            }
        }
        entries
    }

    // `entries` are the rows with what pressing them does and, for a branch, the record a right click can focus on.
    fn section(&self, key: &'static str, title: &str, default_open: bool, entries: Vec<Entry>, merged: Option<Merged>) {
        let open = *self.open.borrow_mut().entry(key.to_string()).or_insert(default_open);
        // The remote names above their branches and the folders of a tree are not refs: they are not counted.
        let count = entries.iter().filter(|entry| matches!(entry.action, Action::Reveal(_))).count();
        let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).visible(open).build();
        list.add_css_class("navigation-sidebar");
        link_list(&list, &self.linked);
        let mut actions = Vec::new();
        let mut rows = Vec::new();
        for entry in entries {
            let row = gtk::ListBoxRow::builder()
                .child(&entry.content)
                .activatable(!matches!(entry.action, Action::None))
                .selectable(false)
                .build();
            if let Some(record) = entry.record {
                self.menu(&row, record);
            }
            if let Some(stash) = entry.stash {
                self.stash_menu(&row, stash);
            }
            if let Some(pin) = entry.pin {
                self.pin_menu(&row, pin);
            }
            list.append(&row);
            let own = match &entry.action {
                Action::Fold(own) => Some(own.clone()),
                _ => None,
            };
            rows.push(FoldRow { row, above: entry.above, key: own, arrow: entry.arrow });
            actions.push(entry.action);
        }
        let fold = Rc::new(Fold { rows, state: self.open.clone() });
        fold.show();
        list.connect_row_activated({
            let (reveal, fold) = (self.reveal.clone(), fold.clone());
            move |_, row| match usize::try_from(row.index()).ok().and_then(|index| actions.get(index)) {
                Some(Action::Reveal(hash)) => call(&reveal, hash),
                Some(Action::Fold(key)) => fold.set(key, !fold.is_open(key)),
                _ => {}
            }
        });
        // Left and Right close and open the folders, and Left from a name goes up to its folder.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed({
            let (list, fold) = (list.clone(), fold.clone());
            move |_, key, _, state| {
                let left = match key {
                    gtk::gdk::Key::Left => true,
                    gtk::gdk::Key::Right => false,
                    _ => return glib::Propagation::Proceed,
                };
                if state.intersects(
                    gtk::gdk::ModifierType::CONTROL_MASK
                        | gtk::gdk::ModifierType::ALT_MASK
                        | gtk::gdk::ModifierType::SHIFT_MASK,
                ) {
                    return glib::Propagation::Proceed;
                }
                let at = list
                    .focus_child()
                    .and_then(|child| child.downcast::<gtk::ListBoxRow>().ok())
                    .and_then(|row| usize::try_from(row.index()).ok());
                match at.map(|index| fold.arrow_key(index, left)) {
                    Some(true) => glib::Propagation::Stop,
                    _ => glib::Propagation::Proceed,
                }
            }
        });
        list.add_controller(keys);

        let arrow = gtk::Image::from_icon_name(if open { "pan-down-symbolic" } else { "pan-end-symbolic" });
        let head = gtk::Box::builder().spacing(6).build();
        head.append(&arrow);
        head.append(&gtk::Label::builder().label(title).xalign(0.0).css_classes(["sidebar-title"]).build());
        let counted = match merged.as_ref().filter(|merged| merged.hiding && merged.count > 0) {
            Some(merged) => tr_f!("{count} of {total}", count = count, total = count + merged.count),
            None => count.to_string(),
        };
        head.append(&gtk::Label::builder().label(counted).css_classes(["dim-label", "caption"]).build());
        let button = gtk::Button::builder().child(&head).css_classes(["flat", "sidebar-header"]).build();
        button.connect_clicked({
            let (list, arrow, state) = (list.clone(), arrow.clone(), self.open.clone());
            move |_| {
                let now = !list.is_visible();
                list.set_visible(now);
                arrow.set_icon_name(Some(if now { "pan-down-symbolic" } else { "pan-end-symbolic" }));
                state.borrow_mut().insert(key.to_string(), now);
            }
        });
        // A section of branches that has merged ones carries the switch that leaves them out, at the end of its heading.
        match merged.filter(|merged| merged.count > 0) {
            Some(merged) => {
                let toggle = gtk::ToggleButton::builder()
                    .icon_name("view-conceal-symbolic")
                    .active(merged.hiding)
                    .valign(gtk::Align::Center)
                    .margin_end(12)
                    .css_classes(["flat", "merged-toggle"])
                    .build();
                toggle.set_tooltip_text(Some(&if merged.hiding {
                    tr_nf!(
                        "{count} branch merged into {base} is hidden. Press to show it",
                        "{count} branches merged into {base} are hidden. Press to show them",
                        merged.count,
                        base = merged.base
                    )
                } else {
                    tr_nf!(
                        "Hide the {count} branch merged into {base}",
                        "Hide the {count} branches merged into {base}",
                        merged.count,
                        base = merged.base
                    )
                }));
                toggle.connect_toggled(|toggle| {
                    let settings = crate::settings::shared();
                    settings.set_hide_merged(toggle.is_active());
                    if let Err(message) = settings.save() {
                        eprintln!("git-atlas: could not save the settings: {message}");
                    }
                });
                button.set_hexpand(true);
                let head = gtk::Box::builder().spacing(2).build();
                head.append(&button);
                head.append(&toggle);
                self.content.append(&head);
            }
            None => self.content.append(&button),
        }
        self.content.append(&list);
    }

    // The same for a stash: its menu is made when it opens, from the record the row was built with.
    fn stash_menu(&self, row: &gtk::ListBoxRow, stash: StashRecord) {
        let chose = self.chose.clone();
        let open = Rc::new(move |row: &gtk::ListBoxRow, at: Option<(f64, f64)>| {
            let send: Rc<dyn Fn(Pick)> = Rc::new({
                let chose = chose.clone();
                move |pick| call(&chose, &pick)
            });
            menu::show(row, stash_menu::sections(&stash, row.upcast_ref(), send), at);
        });
        menu::on_right_click(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move |x, y| {
                if let Some(row) = row.upgrade() {
                    open(&row, Some((x, y)));
                }
            }
        });
        menu::on_menu_key(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move || {
                if let Some(row) = row.upgrade() {
                    open(&row, None);
                }
            }
        });
    }

    // The same for a pinned commit.
    fn pin_menu(&self, row: &gtk::ListBoxRow, pin: Pin) {
        let chose = self.chose.clone();
        let open = Rc::new(move |row: &gtk::ListBoxRow, at: Option<(f64, f64)>| {
            let send: Rc<dyn Fn(Pick)> = Rc::new({
                let chose = chose.clone();
                move |pick| call(&chose, &pick)
            });
            menu::show(row, pin_menu::sections(&pin, row.upcast_ref(), send), at);
        });
        menu::on_right_click(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move |x, y| {
                if let Some(row) = row.upgrade() {
                    open(&row, Some((x, y)));
                }
            }
        });
        menu::on_menu_key(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move || {
                if let Some(row) = row.upgrade() {
                    open(&row, None);
                }
            }
        });
    }

    // A right click on a ref, or the menu key on its row, opens what can be done with it. The branch checked out is looked up when the
    // menu opens, because a checkout changes it.
    fn menu(&self, row: &gtk::ListBoxRow, record: RefRecord) {
        if record.kind != RefKind::Tag {
            let (card, name) = (self.card.clone(), record.name.clone());
            crate::hover::attach(row, true, move |_| card.borrow().as_ref().and_then(|f| f(&name)));
        }
        let (shown, focus, chose) = (self.shown.clone(), self.focus.clone(), self.chose.clone());
        let open = Rc::new(move |row: &gtk::ListBoxRow, at: Option<(f64, f64)>| {
            let head = shown
                .borrow()
                .as_ref()
                .and_then(|refs| refs.branches.iter().find(|branch| branch.current).map(|branch| branch.name.clone()));
            let send: Rc<dyn Fn(Pick)> = Rc::new({
                let chose = chose.clone();
                move |pick| call(&chose, &pick)
            });
            let keep: Option<Rc<dyn Fn()>> = (record.kind != RefKind::Tag).then(|| {
                let (focus, record) = (focus.clone(), record.clone());
                Rc::new(move || call(&focus, &record)) as Rc<dyn Fn()>
            });
            menu::show(row, ref_menu::sections(&record, head.as_deref(), row.upcast_ref(), send, keep), at);
        });
        menu::on_right_click(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move |x, y| {
                if let Some(row) = row.upgrade() {
                    open(&row, Some((x, y)));
                }
            }
        });
        menu::on_menu_key(row, {
            let (row, open) = (row.downgrade(), open.clone());
            move || {
                if let Some(row) = row.upgrade() {
                    open(&row, None);
                }
            }
        });
    }
}

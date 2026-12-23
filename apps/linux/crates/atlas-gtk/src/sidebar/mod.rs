//! The sidebar: the pull request lists and the inbox, the pages of the repository, and its branches, remotes, tags and stashes, as in
//! the macOS sidebar. Pressing a ref shows its commit in the graph, and a right click on a branch offers to keep it in focus.

mod rows;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use atlas_core::{RefKind, RefRecord, RefsData};
use atlas_github::scopes::PullsScope;

use crate::icons;
use gtk::glib;
use gtk::prelude::*;

type Callback<T> = Rc<RefCell<Option<Box<dyn Fn(&T)>>>>;

/// What a repository window shows: a page of the repository, one of the pull request lists, or the inbox.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Graph,
    Changes,
    Pulls(PullsScope),
    Inbox,
}

// The rows of the list, top down: the four pull request lists, the inbox, then the pages of the repository.
const INBOX_ROW: i32 = PullsScope::ALL.len() as i32;
const GRAPH_ROW: i32 = INBOX_ROW + 1;

impl Place {
    fn row(self) -> i32 {
        match self {
            Place::Pulls(scope) => PullsScope::ALL.iter().position(|each| *each == scope).unwrap_or(0) as i32,
            Place::Inbox => INBOX_ROW,
            Place::Graph => GRAPH_ROW,
            Place::Changes => GRAPH_ROW + 1,
        }
    }

    fn at(row: i32) -> Option<Self> {
        match row {
            0..INBOX_ROW => PullsScope::ALL.get(row as usize).map(|scope| Place::Pulls(*scope)),
            INBOX_ROW => Some(Place::Inbox),
            GRAPH_ROW => Some(Place::Graph),
            _ => Some(Place::Changes),
        }
    }
}

// What a row does when it is pressed.
enum Action {
    Reveal(String),
    None,
}

#[derive(Clone)]
pub struct Sidebar {
    widget: gtk::Widget,
    nav: gtk::ListBox,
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
    open: Rc<RefCell<HashMap<&'static str, bool>>>,
    reveal: Callback<str>,
    focus: Callback<RefRecord>,
}

fn badge() -> gtk::Label {
    gtk::Label::builder().css_classes(["changes-badge"]).visible(false).build()
}

// The name of a group of rows, in the style of the section titles of the refs below.
fn caption(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).margin_start(12).margin_top(10).margin_bottom(2).css_classes(["sidebar-title"]).build()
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

// One list for the places, so that one row is marked at a time: the pull request lists, the inbox, and the Git pages with the count of
// changes on the Changes row.
fn places() -> (gtk::ListBox, Vec<gtk::Label>, gtk::Label, gtk::Label) {
    let nav = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).css_classes(["navigation-sidebar"]).margin_top(4).build();
    let pulls: Vec<gtk::Label> = PullsScope::ALL.iter().map(|_| badge()).collect();
    for (scope, badge) in PullsScope::ALL.iter().zip(&pulls) {
        nav.append(&nav_row(scope.title(), None, Some(badge)));
    }
    let (inbox, changes) = (badge(), badge());
    nav.append(&nav_row("Inbox", None, Some(&inbox)));
    nav.append(&nav_row("Graph", Some(icons::BRANCH), None));
    nav.append(&nav_row("Changes", Some(icons::CHANGES), Some(&changes)));
    nav.set_header_func(|row, _| {
        let title = match row.index() {
            0 => Some("Pull requests"),
            INBOX_ROW => Some("Inbox"),
            GRAPH_ROW => Some("Git"),
            _ => None,
        };
        row.set_header(title.map(caption).as_ref());
    });
    (nav, pulls, inbox, changes)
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

impl Sidebar {
    pub fn new() -> Self {
        let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).margin_top(8).margin_bottom(12).build();
        let scroller = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&content).build();
        let (nav, pulls_badges, inbox_badge, changes_badge) = places();
        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        widget.add_css_class("refs-pane");
        widget.append(&nav);
        widget.append(&scroller);
        let sidebar = Sidebar {
            widget: widget.upcast(),
            nav,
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
        };
        // A press, or Return on a row. The mark alone is not a choice: the list marks the first row when it takes the focus.
        sidebar.nav.connect_row_activated({
            let go = sidebar.go.clone();
            move |_, row| {
                if let Some(place) = Place::at(row.index()) {
                    call(&go, &place);
                }
            }
        });
        sidebar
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

    /// Shows or hides the pages of the repository, which only a window that holds one has.
    pub fn set_git(&self, shown: bool) {
        self.git.set(shown);
        for index in [GRAPH_ROW, GRAPH_ROW + 1] {
            if let Some(row) = self.nav.row_at_index(index) {
                row.set_visible(shown);
            }
        }
        self.mark();
    }

    fn mark(&self) {
        let place = self.place.get();
        match self.nav.row_at_index(place.row()) {
            Some(row) if self.git.get() || !matches!(place, Place::Graph | Place::Changes) => self.nav.select_row(Some(&row)),
            _ => self.nav.unselect_all(),
        }
    }

    pub fn set_change_count(&self, count: usize) {
        count_on(&self.changes_badge, count);
    }

    /// The count of one pull request list. A count of nothing shows no badge, as in the macOS sidebar.
    pub fn set_pulls(&self, scope: PullsScope, count: usize) {
        if let Some(badge) = PullsScope::ALL.iter().position(|each| *each == scope).and_then(|index| self.pulls_badges.get(index)) {
            count_on(badge, count);
        }
    }

    pub fn set_unread(&self, count: usize) {
        count_on(&self.inbox_badge, count);
    }

    /// Puts the keyboard on the page that shows, in the list of places.
    pub fn focus(&self) -> bool {
        match self.nav.selected_row() {
            Some(row) => row.grab_focus(),
            None => self.nav.grab_focus(),
        }
    }

    pub fn widget(&self) -> &gtk::Widget {
        &self.widget
    }

    /// Called with the hash of the commit a pressed row stands for.
    pub fn connect_reveal(&self, f: impl Fn(&str) + 'static) {
        *self.reveal.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the branch a user asked to keep in focus.
    pub fn connect_focus(&self, f: impl Fn(&RefRecord) + 'static) {
        *self.focus.borrow_mut() = Some(Box::new(f));
    }

    pub fn set(&self, refs: &RefsData) {
        if self.shown.borrow().as_ref() == Some(refs) {
            return;
        }
        while let Some(child) = self.content.first_child() {
            self.content.remove(&child);
        }
        let mut branches: Vec<&RefRecord> = refs.branches.iter().collect();
        branches.sort_by_key(|record| !record.current);
        self.section("branches", "Branches", true, branches.iter().map(|record| self.ref_row(record, None)).collect());
        if !refs.remote_names.is_empty() {
            let mut entries = Vec::new();
            for remote in &refs.remote_names {
                entries.push((rows::remote_row(remote), Action::None, None));
                entries.extend(refs.remotes.iter().filter(|record| record.remote.as_deref() == Some(remote)).map(|record| self.ref_row(record, Some(remote))));
            }
            self.section("remotes", "Remotes", true, entries);
        }
        if !refs.tags.is_empty() {
            self.section("tags", "Tags", false, refs.tags.iter().map(|record| self.ref_row(record, None)).collect());
        }
        if !refs.stashes.is_empty() {
            self.section("stashes", "Stashes", true, refs.stashes.iter().map(|stash| (rows::stash_row(stash), Action::Reveal(stash.base.clone()), None)).collect());
        }
        self.shown.replace(Some(refs.clone()));
    }

    fn ref_row(&self, record: &RefRecord, under: Option<&str>) -> (gtk::Box, Action, Option<RefRecord>) {
        let focusable = record.kind != RefKind::Tag;
        (rows::ref_row(record, under), Action::Reveal(record.hash.clone()), focusable.then(|| record.clone()))
    }

    // `entries` are the rows with what pressing them does and, for a branch, the record a right click can focus on.
    fn section(&self, key: &'static str, title: &str, default_open: bool, entries: Vec<(gtk::Box, Action, Option<RefRecord>)>) {
        let open = *self.open.borrow_mut().entry(key).or_insert(default_open);
        // The remote names above their branches are not refs: they are not counted.
        let count = entries.iter().filter(|(_, action, _)| !matches!(action, Action::None)).count();
        let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).visible(open).build();
        list.add_css_class("navigation-sidebar");
        let mut actions = Vec::new();
        for (content, action, record) in entries {
            let row = gtk::ListBoxRow::builder().child(&content).activatable(!matches!(action, Action::None)).selectable(false).build();
            if let Some(record) = record {
                self.menu(&row, record);
            }
            list.append(&row);
            actions.push(action);
        }
        list.connect_row_activated({
            let reveal = self.reveal.clone();
            move |_, row| {
                if let Some(Action::Reveal(hash)) = usize::try_from(row.index()).ok().and_then(|index| actions.get(index)) {
                    call(&reveal, hash);
                }
            }
        });

        let arrow = gtk::Image::from_icon_name(if open { "pan-down-symbolic" } else { "pan-end-symbolic" });
        let head = gtk::Box::builder().spacing(6).build();
        head.append(&arrow);
        head.append(&gtk::Label::builder().label(title).xalign(0.0).css_classes(["sidebar-title"]).build());
        head.append(&gtk::Label::builder().label(count.to_string()).css_classes(["dim-label", "caption"]).build());
        let button = gtk::Button::builder().child(&head).css_classes(["flat", "sidebar-header"]).build();
        button.connect_clicked({
            let (list, arrow, state) = (list.clone(), arrow.clone(), self.open.clone());
            move |_| {
                let now = !list.is_visible();
                list.set_visible(now);
                arrow.set_icon_name(Some(if now { "pan-down-symbolic" } else { "pan-end-symbolic" }));
                state.borrow_mut().insert(key, now);
            }
        });
        self.content.append(&button);
        self.content.append(&list);
    }

    // A right click on a branch row opens a one item menu.
    fn menu(&self, row: &gtk::ListBoxRow, record: RefRecord) {
        let click = gtk::GestureClick::builder().button(3).build();
        click.connect_pressed({
            let (row, focus) = (row.downgrade(), self.focus.clone());
            move |_, _, x, y| {
                let Some(row) = row.upgrade() else { return };
                let item = gtk::Button::builder().label("Focus the graph on this branch").css_classes(["flat"]).build();
                let popover = gtk::Popover::builder().child(&item).has_arrow(false).build();
                popover.set_parent(&row);
                popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                item.connect_clicked({
                    let (popover, focus, record) = (popover.clone(), focus.clone(), record.clone());
                    move |_| {
                        popover.popdown();
                        call(&focus, &record);
                    }
                });
                popover.connect_closed(|popover| {
                    let popover = popover.clone();
                    glib::idle_add_local_once(move || popover.unparent());
                });
                popover.popup();
            }
        });
        row.add_controller(click);
    }
}

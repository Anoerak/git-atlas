//! The sidebar: the branches, remotes, tags and stashes of the repository. Pressing a row shows its commit in the graph, and a
//! right click on a branch offers to keep it in focus.

mod rows;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use atlas_core::{RefKind, RefRecord, RefsData};

use crate::icons;
use gtk::glib;
use gtk::prelude::*;

type Callback<T> = Rc<RefCell<Option<Box<dyn Fn(&T)>>>>;

/// The two pages of a repository window.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Graph,
    Changes,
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
    page: Callback<Page>,
    content: gtk::Box,
    shown: Rc<RefCell<Option<RefsData>>>,
    // Which sections are open, kept across refreshes. Branches, remotes and stashes start open, tags closed, as on macOS.
    open: Rc<RefCell<HashMap<&'static str, bool>>>,
    reveal: Callback<str>,
    focus: Callback<RefRecord>,
}

// The Git section: a row for each page. The count of changes sits on the Changes row.
fn pages() -> (gtk::ListBox, gtk::Label) {
    let nav = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).css_classes(["navigation-sidebar"]).margin_top(8).build();
    let badge = gtk::Label::builder().css_classes(["changes-badge"]).visible(false).build();
    for (title, icon, extra) in [("Graph", icons::BRANCH, None), ("Changes", icons::CHANGES, Some(&badge))] {
        let row = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).css_classes(["sidebar-row"]).build();
        let image = icons::image(icon, 14);
        image.set_width_request(16);
        image.add_css_class("row-icon");
        row.append(&image);
        row.append(&gtk::Label::builder().label(title).xalign(0.0).hexpand(true).build());
        if let Some(badge) = extra {
            row.append(badge);
        }
        nav.append(&gtk::ListBoxRow::builder().child(&row).build());
    }
    nav.select_row(nav.row_at_index(0).as_ref());
    (nav, badge)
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
        let (nav, changes_badge) = pages();
        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        widget.add_css_class("refs-pane");
        widget.append(&nav);
        widget.append(&scroller);
        let sidebar = Sidebar {
            widget: widget.upcast(),
            nav,
            changes_badge,
            page: Rc::default(),
            content,
            shown: Rc::default(),
            open: Rc::default(),
            reveal: Rc::default(),
            focus: Rc::default(),
        };
        sidebar.nav.connect_row_activated({
            let page = sidebar.page.clone();
            move |_, row| call(&page, &if row.index() == 0 { Page::Graph } else { Page::Changes })
        });
        sidebar
    }

    /// Called when the Graph or the Changes row is pressed.
    pub fn connect_page(&self, f: impl Fn(&Page) + 'static) {
        *self.page.borrow_mut() = Some(Box::new(f));
    }

    /// Marks the page that is shown. Pressing a row calls `connect_page`; this does not.
    pub fn set_page(&self, page: Page) {
        if let Some(row) = self.nav.row_at_index(if page == Page::Graph { 0 } else { 1 }) {
            self.nav.select_row(Some(&row));
        }
    }

    pub fn set_change_count(&self, count: usize) {
        self.changes_badge.set_label(&count.to_string());
        self.changes_badge.set_visible(count > 0);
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

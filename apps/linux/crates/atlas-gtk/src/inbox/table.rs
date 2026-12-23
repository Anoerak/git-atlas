//! The inbox table: a header to sort by, the days and the threads below it, a menu on the right button, and the keys D and M for the
//! thread that is selected. The selection stays on its thread while the list changes under it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use atlas_github::notification::Notification;
use gtk::{gdk, gio, glib};

use super::row_view::{DOT_WIDTH, InboxRow, REASON_WIDTH, TYPE_WIDTH};
use super::rows::{Entry, Order, Sort};
use crate::pulls::look::{REPO_WIDTH, UPDATED_WIDTH};
use crate::pulls::row_view::text;
use crate::splice::splice_store;

/// What the table asks the window to do.
#[derive(Clone)]
pub struct Callbacks {
    pub toggle_group: Rc<dyn Fn(&str)>,
    pub sort: Rc<dyn Fn(Sort)>,
    pub open: Rc<dyn Fn(&Notification)>,
    pub done: Rc<dyn Fn(&Notification)>,
    pub mute: Rc<dyn Fn(&Notification)>,
    pub only_repo: Rc<dyn Fn(&str)>,
    /// The selected thread changed, or went.
    pub selected: Rc<dyn Fn()>,
}

// The column, its title (empty for the two that are a dot and an icon), what it is called when pointed at, and its width (0 takes the rest).
const COLUMNS: [(Sort, &str, &str, i32); 6] = [
    (Sort::Unread, "", "Unread first", DOT_WIDTH),
    (Sort::Type, "", "Kind of thread", TYPE_WIDTH),
    (Sort::Repository, "Repository", "Repository", REPO_WIDTH),
    (Sort::Subject, "Subject", "Subject", 0),
    (Sort::Reason, "Reason", "Reason", REASON_WIDTH),
    (Sort::Updated, "Updated", "Updated", UPDATED_WIDTH),
];

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

#[derive(Clone)]
pub struct InboxTable {
    root: gtk::Box,
    list: gtk::ListView,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    shown: Rc<RefCell<Vec<Entry>>>,
    heads: Rc<Vec<(Sort, gtk::Label)>>,
    picked: Rc<RefCell<Option<String>>>,
    restoring: Rc<Cell<bool>>,
    callbacks: Callbacks,
}

fn header(callbacks: &Callbacks) -> (gtk::Box, Vec<(Sort, gtk::Label)>) {
    let row = gtk::Box::builder().spacing(8).margin_end(12).height_request(26).css_classes(["graph-header"]).build();
    let mut heads = Vec::new();
    for (sort, title, tooltip, width) in COLUMNS {
        let label = text(width, &["dim-label", "heading"]);
        label.set_label(title);
        label.set_tooltip_text(Some(tooltip));
        label.set_hexpand(width == 0);
        let click = gtk::GestureClick::new();
        click.connect_pressed({
            let sort_by = callbacks.sort.clone();
            move |_, _, _, _| sort_by(sort)
        });
        label.add_controller(click);
        label.set_cursor_from_name(Some("pointer"));
        if sort == Sort::Updated {
            label.set_xalign(1.0);
        }
        row.append(&label);
        heads.push((sort, label));
    }
    (row, heads)
}

// Where the right button was pressed, as the line it was pressed on.
fn popup(row: &InboxRow, item: &Notification, target: &Rc<RefCell<Option<Notification>>>, x: f64, y: f64) {
    target.replace(Some(item.clone()));
    let menu = gio::Menu::new();
    let open = gio::Menu::new();
    open.append(Some("Open on GitHub"), Some("thread.open"));
    let settle = gio::Menu::new();
    settle.append(Some("Done"), Some("thread.done"));
    settle.append(Some("Mute"), Some("thread.mute"));
    let copy = gio::Menu::new();
    copy.append(Some("Copy Link"), Some("thread.copy-link"));
    let narrow = gio::Menu::new();
    narrow.append(Some("Only This Repository"), Some("thread.only-repo"));
    for section in [&open, &settle, &copy, &narrow] {
        menu.append_section(None, section);
    }
    let popover = gtk::PopoverMenu::from_model(Some(&menu));
    popover.set_parent(row);
    popover.set_has_arrow(false);
    popover.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    popover.connect_closed(|popover| {
        let popover = popover.clone();
        glib::idle_add_local_once(move || popover.unparent());
    });
    popover.popup();
}

fn actions(list: &gtk::ListView, callbacks: &Callbacks, target: &Rc<RefCell<Option<Notification>>>) {
    let group = gio::SimpleActionGroup::new();
    let add = |name: &str, run: Box<dyn Fn(&Notification)>| {
        let action = gio::SimpleAction::new(name, None);
        let target = target.clone();
        action.connect_activate(move |_, _| {
            if let Some(item) = target.borrow().as_ref() {
                run(item);
            }
        });
        group.add_action(&action);
    };
    add("open", Box::new({ let f = callbacks.open.clone(); move |item| f(item) }));
    add("done", Box::new({ let f = callbacks.done.clone(); move |item| f(item) }));
    add("mute", Box::new({ let f = callbacks.mute.clone(); move |item| f(item) }));
    add("only-repo", Box::new({ let f = callbacks.only_repo.clone(); move |item| f(&item.repo) }));
    let board = list.clone();
    add("copy-link", Box::new(move |item| board.clipboard().set_text(&item.web_url)));
    list.insert_action_group("thread", Some(&group));
}

impl InboxTable {
    pub fn new(callbacks: Callbacks) -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let shown: Rc<RefCell<Vec<Entry>>> = Rc::default();
        let picked: Rc<RefCell<Option<String>>> = Rc::default();
        let restoring = Rc::new(Cell::new(false));
        let target: Rc<RefCell<Option<Notification>>> = Rc::default();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (callbacks, target) = (callbacks.clone(), target.clone());
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let row = InboxRow::new();
                let left = gtk::GestureClick::builder().button(1).build();
                left.connect_pressed({
                    let (row, toggle) = (row.downgrade(), callbacks.toggle_group.clone());
                    move |_, presses, _, _| {
                        if presses == 1 && let Some(Entry::Heading { title, .. }) = row.upgrade().and_then(|row| row.entry()) {
                            toggle(&title);
                        }
                    }
                });
                row.add_controller(left);
                let right = gtk::GestureClick::builder().button(3).build();
                right.connect_pressed({
                    let (row, target) = (row.downgrade(), target.clone());
                    move |_, _, x, y| {
                        if let Some(row) = row.upgrade() && let Some(Entry::Thread { item, .. }) = row.entry() {
                            popup(&row, &item, &target, x, y);
                        }
                    }
                });
                row.add_controller(right);
                item.set_child(Some(&row));
            }
        });
        factory.connect_bind(|_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
            let (Some(row), Some(object)) = (item.child().and_downcast::<InboxRow>(), item.item().and_downcast::<glib::BoxedAnyObject>()) else { return };
            let entry = object.borrow::<Entry>().clone();
            item.set_selectable(matches!(entry, Entry::Thread { .. }));
            item.set_activatable(matches!(entry, Entry::Thread { .. }));
            row.bind(&entry, now_ms());
        });
        let list = gtk::ListView::builder().model(&selection).factory(&factory).css_classes(["pull-list"]).build();
        let thread_at = {
            let shown = shown.clone();
            move |position: u32| match shown.borrow().get(position as usize) {
                Some(Entry::Thread { item, .. }) => Some((**item).clone()),
                _ => None,
            }
        };
        list.connect_activate({
            let (thread_at, open) = (thread_at.clone(), callbacks.open.clone());
            move |_, position| {
                if let Some(item) = thread_at(position) {
                    open(&item);
                }
            }
        });
        selection.connect_selected_notify({
            let (picked, restoring, changed) = (picked.clone(), restoring.clone(), callbacks.selected.clone());
            let thread_at = thread_at.clone();
            move |selection| {
                if restoring.get() {
                    return;
                }
                picked.replace(thread_at(selection.selected()).map(|item| item.id));
                changed();
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let (selection, thread_at, callbacks) = (selection.clone(), thread_at.clone(), callbacks.clone());
            move |_, key, _, state| {
                if state.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK) {
                    return glib::Propagation::Proceed;
                }
                let Some(item) = thread_at(selection.selected()) else { return glib::Propagation::Proceed };
                match key {
                    gdk::Key::d | gdk::Key::D => (callbacks.done)(&item),
                    gdk::Key::m | gdk::Key::M => (callbacks.mute)(&item),
                    _ => return glib::Propagation::Proceed,
                }
                glib::Propagation::Stop
            }
        });
        list.add_controller(keys);
        actions(&list, &callbacks, &target);
        let scroll = gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        let (head, heads) = header(&callbacks);
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        root.append(&head);
        root.append(&scroll);
        Self { root, list, store, selection, shown, heads: Rc::new(heads), picked, restoring, callbacks }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Puts the keyboard on the list, so that the arrow keys, Return, D and M act on it.
    pub fn focus(&self) {
        self.list.grab_focus();
    }

    /// The thread that is selected, if one is.
    pub fn selected(&self) -> Option<Notification> {
        let id = self.picked.borrow().clone()?;
        self.shown.borrow().iter().find_map(|entry| match entry {
            Entry::Thread { item, .. } if item.id == id => Some((**item).clone()),
            _ => None,
        })
    }

    /// Shows `entries`, changing only the lines that differ so that the list keeps its place, keeps the selection on its thread, and marks
    /// the sorting column.
    pub fn set(&self, entries: Vec<Entry>, order: Order) {
        let keep = self.picked.borrow().clone();
        self.restoring.set(true);
        splice_store(&self.store, &mut self.shown.borrow_mut(), entries);
        let position = keep.as_ref().and_then(|id| self.shown.borrow().iter().position(|entry| matches!(entry, Entry::Thread { item, .. } if item.id == *id)));
        self.selection.set_selected(position.map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
        self.restoring.set(false);
        if keep.is_some() && position.is_none() {
            self.picked.replace(None);
            (self.callbacks.selected)();
        }
        for (sort, label) in self.heads.iter() {
            let base = COLUMNS.iter().find(|(known, ..)| known == sort).map_or("", |(_, title, ..)| *title);
            label.set_label(&if *sort == order.sort { format!("{base} {}", if order.ascending { "\u{2191}" } else { "\u{2193}" }).trim().to_string() } else { base.to_string() });
        }
    }
}

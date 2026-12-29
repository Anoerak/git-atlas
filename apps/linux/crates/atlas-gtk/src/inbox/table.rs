//! The inbox table: a header to sort by, the days and the threads below it, a menu on the right button, and the keys D and M for the
//! thread that is selected. The selection stays on its thread while the list changes under it.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_github::notification::Notification;
use gtk::{gdk, gio, glib};

use super::row_view::{DOT_WIDTH, InboxRow, REASON_WIDTH, TYPE_WIDTH};
use super::rows::{Entry, Order, Sort};
use crate::i18n::{n_, tr};
use crate::lock::{self, Views};
use crate::menu;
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
    /// The locked thread changed, or went.
    pub locked: Rc<dyn Fn()>,
}

// The column, its title (empty for the two that are a dot and an icon), what it is called when pointed at, and its width (0 takes the rest).
const COLUMNS: [(Sort, &str, &str, i32); 6] = [
    (Sort::Unread, "", n_("Unread first"), DOT_WIDTH),
    (Sort::Type, "", n_("Kind of thread"), TYPE_WIDTH),
    (Sort::Repository, n_("Repository"), n_("Repository"), REPO_WIDTH),
    (Sort::Subject, n_("Subject"), n_("Subject"), 0),
    (Sort::Reason, n_("Reason"), n_("Reason"), REASON_WIDTH),
    (Sort::Updated, n_("Updated"), n_("Updated"), UPDATED_WIDTH),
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
    views: Views<InboxRow>,
    // The id of the locked thread, the one the inspector shows. The selection of the list is only the highlight that follows the
    // pointer and the keys, and D and M act on it.
    locked: Rc<RefCell<Option<String>>>,
    callbacks: Callbacks,
}

fn is_locked(entry: &Entry, locked: Option<&str>) -> bool {
    matches!(entry, Entry::Thread { item, .. } if Some(item.id.as_str()) == locked)
}

fn mark_rows(views: &Views<InboxRow>, locked: Option<&str>) {
    views.each(|row| lock::mark(row, row.entry().is_some_and(|entry| is_locked(&entry, locked))));
}

fn header(callbacks: &Callbacks) -> (gtk::Box, Vec<(Sort, gtk::Label)>) {
    let row = gtk::Box::builder().spacing(8).margin_end(12).height_request(26).css_classes(["graph-header"]).build();
    let mut heads = Vec::new();
    for (sort, title, tooltip, width) in COLUMNS {
        let label = text(width, &["dim-label", "heading"]);
        label.set_label(&tr(title));
        label.set_tooltip_text(Some(&tr(tooltip)));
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
    open.append(Some(&crate::github::open_on()), Some("thread.open"));
    let settle = gio::Menu::new();
    settle.append(Some(&tr("Done")), Some("thread.done"));
    settle.append(Some(&tr("Mute")), Some("thread.mute"));
    let copy = gio::Menu::new();
    copy.append(Some(&tr("Copy Link")), Some("thread.copy-link"));
    let narrow = gio::Menu::new();
    narrow.append(Some(&tr("Only This Repository")), Some("thread.only-repo"));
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
    add(
        "open",
        Box::new({
            let f = callbacks.open.clone();
            move |item| f(item)
        }),
    );
    add(
        "done",
        Box::new({
            let f = callbacks.done.clone();
            move |item| f(item)
        }),
    );
    add(
        "mute",
        Box::new({
            let f = callbacks.mute.clone();
            move |item| f(item)
        }),
    );
    add(
        "only-repo",
        Box::new({
            let f = callbacks.only_repo.clone();
            move |item| f(&item.repo)
        }),
    );
    let board = list.clone();
    add("copy-link", Box::new(move |item| board.clipboard().set_text(&item.web_url)));
    list.insert_action_group("thread", Some(&group));
}

impl InboxTable {
    pub fn new(callbacks: Callbacks) -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let shown: Rc<RefCell<Vec<Entry>>> = Rc::default();
        let locked: Rc<RefCell<Option<String>>> = Rc::default();
        let views: Views<InboxRow> = Views::default();
        let target: Rc<RefCell<Option<Notification>>> = Rc::default();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (callbacks, target, views) = (callbacks.clone(), target.clone(), views.clone());
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let row = InboxRow::new();
                views.add(&row);
                let left = gtk::GestureClick::builder().button(1).build();
                left.connect_pressed({
                    let (row, toggle) = (row.downgrade(), callbacks.toggle_group.clone());
                    move |_, presses, _, _| {
                        if presses == 1
                            && let Some(Entry::Heading { title, .. }) = row.upgrade().and_then(|row| row.entry())
                        {
                            toggle(&title);
                        }
                    }
                });
                row.add_controller(left);
                let right = gtk::GestureClick::builder().button(3).build();
                right.connect_pressed({
                    let (row, target) = (row.downgrade(), target.clone());
                    move |_, _, x, y| {
                        if let Some(row) = row.upgrade()
                            && let Some(Entry::Thread { item, .. }) = row.entry()
                        {
                            popup(&row, &item, &target, x, y);
                        }
                    }
                });
                row.add_controller(right);
                item.set_child(Some(&row));
            }
        });
        factory.connect_bind({
            let locked = locked.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let (Some(row), Some(object)) =
                    (item.child().and_downcast::<InboxRow>(), item.item().and_downcast::<glib::BoxedAnyObject>())
                else {
                    return;
                };
                let entry = object.borrow::<Entry>().clone();
                item.set_selectable(matches!(entry, Entry::Thread { .. }));
                item.set_activatable(matches!(entry, Entry::Thread { .. }));
                row.bind(&entry, now_ms());
                lock::mark(&row, is_locked(&entry, locked.borrow().as_deref()));
            }
        });
        // A press on a line, or Return on it, locks it: the inspector shows that thread.
        let list = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .single_click_activate(true)
            .css_classes(["pull-list"])
            .build();
        let thread_at = {
            let shown = shown.clone();
            move |position: u32| match shown.borrow().get(position as usize) {
                Some(Entry::Thread { item, .. }) => Some((**item).clone()),
                _ => None,
            }
        };
        // The Menu key opens the menu of the highlighted line, just under it, near its left edge.
        menu::on_menu_key(&list, {
            let (list, target) = (list.downgrade(), target.clone());
            move || {
                let Some(list) = list.upgrade() else { return };
                let Some(row) =
                    menu::selected_row(&list).and_then(|wrapper| wrapper.first_child()).and_downcast::<InboxRow>()
                else {
                    return;
                };
                if let Some(Entry::Thread { item, .. }) = row.entry() {
                    popup(&row, &item, &target, 120.0, f64::from(row.height()));
                }
            }
        });
        list.connect_activate({
            let (thread_at, locked, views, changed) =
                (thread_at.clone(), locked.clone(), views.clone(), callbacks.locked.clone());
            move |_, position| {
                let Some(item) = thread_at(position) else { return };
                if locked.borrow().as_deref() == Some(item.id.as_str()) {
                    return;
                }
                locked.replace(Some(item.id));
                mark_rows(&views, locked.borrow().as_deref());
                changed();
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let (selection, thread_at, callbacks) = (selection.clone(), thread_at.clone(), callbacks.clone());
            move |_, key, _, state| {
                if state.intersects(
                    gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK,
                ) {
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
        let scroll =
            gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        let (head, heads) = header(&callbacks);
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        root.append(&head);
        root.append(&scroll);
        Self { root, list, store, selection, shown, heads: Rc::new(heads), views, locked, callbacks }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Puts the keyboard on the list: the arrow keys move the highlight, Return locks the highlighted thread, and D and M act on it.
    pub fn focus(&self) {
        self.list.grab_focus();
    }

    /// The thread that is locked, if one is.
    pub fn locked(&self) -> Option<Notification> {
        let id = self.locked.borrow().clone()?;
        self.shown.borrow().iter().find_map(|entry| match entry {
            Entry::Thread { item, .. } if item.id == id => Some((**item).clone()),
            _ => None,
        })
    }

    /// Shows `entries`, changing only the lines that differ so that the list keeps its place, keeps the highlight and the lock on their
    /// threads, and marks the sorting column.
    pub fn set(&self, entries: Vec<Entry>, order: Order) {
        let cursor = match self.shown.borrow().get(self.selection.selected() as usize) {
            Some(Entry::Thread { item, .. }) => Some(item.id.clone()),
            _ => None,
        };
        let kept = self.locked.borrow().clone();
        splice_store(&self.store, &mut self.shown.borrow_mut(), entries);
        let at = |id: &Option<String>| {
            id.as_ref().and_then(|id| {
                self.shown
                    .borrow()
                    .iter()
                    .position(|entry| matches!(entry, Entry::Thread { item, .. } if item.id == *id))
            })
        };
        self.selection.set_selected(at(&cursor).map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
        if kept.is_some() && at(&kept).is_none() {
            self.locked.replace(None);
            (self.callbacks.locked)();
        }
        mark_rows(&self.views, self.locked.borrow().as_deref());
        for (sort, label) in self.heads.iter() {
            let base =
                COLUMNS.iter().find(|(known, ..)| known == sort).map_or(String::new(), |(_, title, ..)| tr(title));
            label.set_label(&if *sort == order.sort {
                format!("{base} {}", if order.ascending { "\u{2191}" } else { "\u{2193}" }).trim().to_string()
            } else {
                base.to_string()
            });
        }
    }
}

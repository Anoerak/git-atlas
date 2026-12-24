use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::GraphData;
use atlas_core::focus::BranchFocus;
use gtk::{gdk, gio, glib};

use super::commit_menu::{self, Commit};
use super::row_view::{RowView, text};
use crate::lock::Views;
use crate::menu;
use crate::pick::Pick;
use crate::splice::splice_store;
use super::{AUTHOR_WIDTH, AVATAR_SIZE, DATE_WIDTH, Entry, HASH_WIDTH, Handler, Item, MAX_WIDTH};

fn header() -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).height_request(26).build();
    row.add_css_class("graph-header");
    let label = |width: i32, title: &str| {
        let label = text(width, title, &["dim-label", "heading"]);
        label.set_hexpand(width == 0);
        label
    };
    row.append(&label(0, "GRAPH AND SUBJECT"));
    row.append(&gtk::Box::builder().width_request(AVATAR_SIZE).build());
    row.append(&label(AUTHOR_WIDTH, "AUTHOR"));
    row.append(&label(HASH_WIDTH, "COMMIT"));
    let date = label(DATE_WIDTH, "DATE");
    date.set_xalign(1.0);
    row.append(&date);
    row
}

#[derive(Clone)]
pub struct GraphTable {
    widget: gtk::Widget,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    shown: Rc<RefCell<Vec<Entry>>>,
    focus: Rc<RefCell<Option<Rc<BranchFocus>>>>,
    views: Views<RowView>,
    focus_bar: gtk::Box,
    focus_label: gtk::Label,
    show_more: Handler,
    clear_focus: Handler,
    open_changes: Handler,
    lock: Lock,
    menu: MenuContext,
}

type Chosen = Rc<RefCell<Option<Rc<dyn Fn(Pick)>>>>;

// What the menu of a commit needs when it opens: the rows, to find the commit by its hash, the branch checked out, and who is told
// what was chosen.
#[derive(Clone)]
struct MenuContext {
    shown: Rc<RefCell<Vec<Entry>>>,
    head: Rc<RefCell<Option<String>>>,
    // The commit chosen for Compare, which the next menu offers to compare with.
    selected: Rc<RefCell<Option<String>>>,
    chosen: Chosen,
    selection: gtk::SingleSelection,
}

impl MenuContext {
    // The highlight goes to the row the menu is about, as a press would put it.
    fn open(&self, parent: &gtk::Widget, hash: &str, at: Option<(f64, f64)>) {
        let found = self.shown.borrow().iter().enumerate().find_map(|(index, entry)| match entry {
            Entry::Row(item) if item.row.hash == hash && item.row.wip.is_none() => Some((index, Commit { hash: item.row.hash.clone(), subject: item.row.subject.clone(), is_merge: item.row.parents.len() > 1 })),
            _ => None,
        });
        let (Some((index, commit)), Some(chosen)) = (found, self.chosen.borrow().clone()) else { return };
        self.selection.set_selected(index as u32);
        let head = self.head.borrow().clone();
        let selected = self.selected.borrow().clone();
        menu::show(parent, commit_menu::sections(&commit, head.as_deref(), selected.as_deref(), parent, chosen), at);
    }
}

type Picked = Rc<RefCell<Option<Box<dyn Fn(&str)>>>>;

// The commit whose details are shown, by hash. The selection of the list is only the highlight that follows the pointer and the keys:
// a press, or Return, moves the lock to a row, and a read of the repository keeps it where it is.
#[derive(Clone)]
struct Lock {
    hash: Rc<RefCell<Option<String>>>,
    views: Views<RowView>,
    picked: Picked,
}

impl Lock {
    fn set(&self, hash: Option<&str>) {
        self.hash.replace(hash.map(str::to_string));
        self.views.each(|view| view.mark_locked(hash));
    }

    fn pick(&self, hash: &str) {
        self.set(Some(hash));
        if let Some(f) = self.picked.borrow().as_ref() {
            f(hash);
        }
    }
}

impl GraphTable {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let focus: Rc<RefCell<Option<Rc<BranchFocus>>>> = Rc::default();
        let shown: Rc<RefCell<Vec<Entry>>> = Rc::default();
        let views: Views<RowView> = Views::default();
        let (show_more, clear_focus, open_changes) = (Handler::default(), Handler::default(), Handler::default());
        let lock = Lock { hash: Rc::default(), views: views.clone(), picked: Rc::default() };
        let menu = MenuContext { shown: shown.clone(), head: Rc::default(), selected: Rc::default(), chosen: Rc::default(), selection: selection.clone() };
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (views, show_more, menu) = (views.clone(), show_more.clone(), menu.clone());
            move |_, item| {
                if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                    let view = RowView::new(show_more.clone());
                    views.add(&view);
                    // A right click on a commit opens its menu where the pointer is.
                    let (weak, menu) = (view.downgrade(), menu.clone());
                    menu::on_right_click(&view, move |x, y| {
                        if let Some(view) = weak.upgrade() {
                            menu.open(view.upcast_ref(), &view.hash(), Some((x, y)));
                        }
                    });
                    item.set_child(Some(&view));
                }
            }
        });
        factory.connect_bind({
            let (focus, locked) = (focus.clone(), lock.hash.clone());
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let (Some(view), Some(object)) = (item.child().and_downcast::<RowView>(), item.item().and_downcast::<glib::BoxedAnyObject>()) else { return };
                let entry = object.borrow::<Entry>();
                // The button that reads more commits is not a commit: it is neither selected nor opened.
                let is_row = matches!(*entry, Entry::Row(_));
                item.set_selectable(is_row);
                item.set_activatable(is_row);
                view.bind(&entry, glib::real_time() / 1_000_000, focus.borrow().as_ref());
                view.mark_locked(locked.borrow().as_deref());
            }
        });
        // A press on a commit, or Return on it, locks it; a press on the uncommitted row opens the Changes page.
        let list = gtk::ListView::builder().model(&selection).factory(&factory).single_click_activate(true).build();
        list.add_css_class("graph-list");
        let scroller = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let focus_label = gtk::Label::builder().xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).build();
        let clear = gtk::Button::builder().label("Clear focus").tooltip_text("Show every commit again (Esc)").build();
        clear.add_css_class("flat");
        let focus_bar = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).visible(false).build();
        focus_bar.add_css_class("focus-bar");
        focus_bar.append(&focus_label);
        focus_bar.append(&clear);
        clear.connect_clicked({
            let clear_focus = clear_focus.clone();
            move |_| clear_focus.call()
        });
        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        column.append(&header());
        column.append(&scroller);
        column.append(&focus_bar);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let (focus, clear_focus) = (focus.clone(), clear_focus.clone());
            move |_, key, _, _| {
                if key == gdk::Key::Escape && focus.borrow().is_some() {
                    clear_focus.call();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        });
        column.add_controller(keys);
        // Menu or Shift+F10 opens the menu of the highlighted commit, at its row.
        menu::on_menu_key(&list, {
            let (menu, views, selection) = (menu.clone(), views.clone(), selection.clone());
            move || {
                let hash = match menu.shown.borrow().get(selection.selected() as usize) {
                    Some(Entry::Row(item)) => item.row.hash.clone(),
                    _ => return,
                };
                let row = std::cell::RefCell::new(None);
                views.each(|view| {
                    if view.hash() == hash {
                        row.replace(Some(view.clone()));
                    }
                });
                if let Some(row) = row.take() {
                    menu.open(row.upcast_ref(), &hash, None);
                }
            }
        });
        list.connect_activate({
            let (shown, open_changes, lock) = (shown.clone(), open_changes.clone(), lock.clone());
            move |_, position| {
                let pressed = match shown.borrow().get(position as usize) {
                    Some(Entry::Row(item)) => (item.row.wip.is_some(), item.row.hash.clone()),
                    _ => return,
                };
                match pressed {
                    (true, _) => open_changes.call(),
                    (false, hash) => lock.pick(&hash),
                }
            }
        });
        let clamp = adw::Clamp::builder().unit(adw::LengthUnit::Px).maximum_size(MAX_WIDTH).tightening_threshold(MAX_WIDTH).child(&column).build();
        GraphTable {
            widget: clamp.upcast(),
            store,
            selection,
            list,
            shown,
            focus,
            views,
            focus_bar,
            focus_label,
            show_more,
            clear_focus,
            open_changes,
            lock,
            menu,
        }
    }

    /// Called with what the user chose in the menu of a commit.
    pub fn connect_pick(&self, f: impl Fn(Pick) + 'static) {
        self.menu.chosen.replace(Some(Rc::new(f)));
    }

    pub fn widget(&self) -> &gtk::Widget {
        &self.widget
    }

    /// Puts the keyboard on the commits.
    pub fn focus(&self) {
        self.list.grab_focus();
    }

    /// Called when the button after the last commit is pressed.
    pub fn connect_show_more(&self, f: impl Fn() + 'static) {
        self.show_more.set(f);
    }

    /// Called when the uncommitted row is pressed.
    pub fn connect_open_changes(&self, f: impl Fn() + 'static) {
        self.open_changes.set(f);
    }

    /// Called with the hash of a commit the user locks, or that `select` locks.
    pub fn connect_picked(&self, f: impl Fn(&str) + 'static) {
        *self.lock.picked.borrow_mut() = Some(Box::new(f));
    }

    /// Called for the button of the focus bar and for Esc while a branch is in focus.
    pub fn connect_clear_focus(&self, f: impl Fn() + 'static) {
        self.clear_focus.set(f);
    }

    /// Shows these rows. Only the rows that differ from the ones shown are replaced.
    pub fn set(&self, graph: &GraphData) {
        self.menu.head.replace(graph.head_name.clone());
        let mut items: Vec<Entry> = graph.rows.iter().map(|row| Entry::Row(Box::new(Item { row: row.clone(), lane_count: graph.lane_count }))).collect();
        if graph.has_more {
            items.push(Entry::More);
        }
        #[cfg_attr(not(debug_assertions), allow(unused_variables))]
        let changed = splice_store(&self.store, &mut self.shown.borrow_mut(), items);
        #[cfg(debug_assertions)]
        if changed {
            self.select_for_capture();
        }
    }

    // GITATLAS_SELECT=<hash prefix> locks that commit without a click, to capture the locked row.
    #[cfg(debug_assertions)]
    fn select_for_capture(&self) {
        let Ok(prefix) = std::env::var("GITATLAS_SELECT") else { return };
        let found = self.shown.borrow().iter().enumerate().find_map(|(index, entry)| match entry {
            Entry::Row(item) if item.row.hash.starts_with(&prefix) => Some((index, item.row.hash.clone())),
            _ => None,
        });
        if let Some((index, hash)) = found {
            self.selection.set_selected(index as u32);
            self.lock.pick(&hash);
        }
    }

    fn position(&self, hash: &str) -> Option<usize> {
        self.shown.borrow().iter().position(|entry| matches!(entry, Entry::Row(item) if item.row.hash == hash))
    }

    /// Highlights a commit, scrolls to it and locks it. False when it is not shown.
    pub fn select(&self, hash: &str) -> bool {
        let Some(index) = self.position(hash) else { return false };
        self.selection.set_selected(index as u32);
        self.list.scroll_to(index as u32, gtk::ListScrollFlags::NONE, None);
        self.lock.pick(hash);
        true
    }

    /// The hash of the commit that is locked, if one is.
    pub fn locked_hash(&self) -> Option<String> {
        self.lock.hash.borrow().clone()
    }

    /// Moves the lock to a commit where it is, without telling the handler of `connect_picked`: the window keeps the commit it chose
    /// across a read. With no highlight yet, the highlight starts on that commit. False when it is not shown.
    pub fn set_locked(&self, hash: &str) -> bool {
        self.lock.set(Some(hash));
        let Some(index) = self.position(hash) else { return false };
        if self.selection.selected() == gtk::INVALID_LIST_POSITION {
            self.selection.set_selected(index as u32);
        }
        true
    }

    /// The commit chosen for Compare, or None once the comparison has been opened.
    pub fn set_compare_selected(&self, hash: Option<String>) {
        self.menu.selected.replace(hash);
    }

    /// The branch kept in focus, or None. The rows shown are redrawn at once.
    pub fn set_focus(&self, focus: Option<BranchFocus>) {
        if self.focus.borrow().as_deref() == focus.as_ref() {
            return;
        }
        let focus = focus.map(Rc::new);
        match &focus {
            Some(plan) => self.focus_label.set_label(&plan.text()),
            None => self.focus_label.set_label(""),
        }
        self.focus_bar.set_visible(focus.is_some());
        self.focus.replace(focus.clone());
        self.views.each(|view| view.apply_focus(focus.as_ref()));
    }
}

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::GraphData;
use atlas_core::focus::BranchFocus;
use gtk::{gdk, gio, glib};

use super::row_view::{RowView, text};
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
    views: Rc<RefCell<Vec<glib::WeakRef<RowView>>>>,
    focus_bar: gtk::Box,
    focus_label: gtk::Label,
    show_more: Handler,
    clear_focus: Handler,
    open_changes: Handler,
    picked: Picked,
    // While above zero, a change of the selection is ours or GTK's own adjustment to changed rows, not the user's.
    quiet: Rc<Cell<u32>>,
}

type Picked = Rc<RefCell<Option<Box<dyn Fn(&str)>>>>;

impl GraphTable {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let focus: Rc<RefCell<Option<Rc<BranchFocus>>>> = Rc::default();
        let shown: Rc<RefCell<Vec<Entry>>> = Rc::default();
        let views: Rc<RefCell<Vec<glib::WeakRef<RowView>>>> = Rc::default();
        let (show_more, clear_focus, open_changes) = (Handler::default(), Handler::default(), Handler::default());
        let (picked, quiet): (Picked, Rc<Cell<u32>>) = (Rc::default(), Rc::default());
        selection.connect_selected_notify({
            let (shown, picked, quiet) = (shown.clone(), picked.clone(), quiet.clone());
            move |selection| {
                if quiet.get() > 0 {
                    return;
                }
                let hash = match shown.borrow().get(selection.selected() as usize) {
                    Some(Entry::Row(item)) => item.row.hash.clone(),
                    _ => return,
                };
                if let Some(f) = picked.borrow().as_ref() {
                    f(&hash);
                }
            }
        });
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (views, show_more) = (views.clone(), show_more.clone());
            move |_, item| {
                if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                    let view = RowView::new(show_more.clone());
                    views.borrow_mut().push(view.downgrade());
                    item.set_child(Some(&view));
                }
            }
        });
        factory.connect_bind({
            let focus = focus.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let (Some(view), Some(object)) = (item.child().and_downcast::<RowView>(), item.item().and_downcast::<glib::BoxedAnyObject>()) else { return };
                let entry = object.borrow::<Entry>();
                // The button that reads more commits is not a commit: it is neither selected nor opened.
                let is_row = matches!(*entry, Entry::Row(_));
                item.set_selectable(is_row);
                item.set_activatable(is_row);
                view.bind(&entry, glib::real_time() / 1_000_000, focus.borrow().as_ref());
            }
        });
        // One click on the uncommitted row opens the Changes page: a click on a commit only selects it.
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
        list.connect_activate({
            let (shown, open_changes) = (shown.clone(), open_changes.clone());
            move |_, position| {
                if matches!(shown.borrow().get(position as usize), Some(Entry::Row(item)) if item.row.wip.is_some()) {
                    open_changes.call();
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
            picked,
            quiet,
        }
    }

    pub fn widget(&self) -> &gtk::Widget {
        &self.widget
    }

    /// Called when the button after the last commit is pressed.
    pub fn connect_show_more(&self, f: impl Fn() + 'static) {
        self.show_more.set(f);
    }

    /// Called when the uncommitted row is pressed.
    pub fn connect_open_changes(&self, f: impl Fn() + 'static) {
        self.open_changes.set(f);
    }

    /// Called with the hash of a commit the user selects, or that `select` selects. The uncommitted row has the hash "wip".
    pub fn connect_picked(&self, f: impl Fn(&str) + 'static) {
        *self.picked.borrow_mut() = Some(Box::new(f));
    }

    /// Called for the button of the focus bar and for Esc while a branch is in focus.
    pub fn connect_clear_focus(&self, f: impl Fn() + 'static) {
        self.clear_focus.set(f);
    }

    /// Shows these rows. Only the rows that differ from the ones shown are replaced.
    pub fn set(&self, graph: &GraphData) {
        let mut items: Vec<Entry> = graph.rows.iter().map(|row| Entry::Row(Box::new(Item { row: row.clone(), lane_count: graph.lane_count }))).collect();
        if graph.has_more {
            items.push(Entry::More);
        }
        self.quiet.set(self.quiet.get() + 1);
        #[cfg_attr(not(debug_assertions), allow(unused_variables))]
        let changed = splice_store(&self.store, &mut self.shown.borrow_mut(), items);
        self.quiet.set(self.quiet.get() - 1);
        #[cfg(debug_assertions)]
        if changed {
            self.select_for_capture();
        }
    }

    // GITATLAS_SELECT=<hash prefix> selects that commit without a click, to capture the selected row.
    #[cfg(debug_assertions)]
    fn select_for_capture(&self) {
        let Ok(prefix) = std::env::var("GITATLAS_SELECT") else { return };
        let index = self.shown.borrow().iter().position(|entry| matches!(entry, Entry::Row(item) if item.row.hash.starts_with(&prefix)));
        if let Some(index) = index {
            self.selection.set_selected(index as u32);
        }
    }

    fn position(&self, hash: &str) -> Option<usize> {
        self.shown.borrow().iter().position(|entry| matches!(entry, Entry::Row(item) if item.row.hash == hash))
    }

    /// Selects a commit and scrolls to it. False when it is not shown.
    pub fn select(&self, hash: &str) -> bool {
        let Some(index) = self.position(hash) else { return false };
        self.selection.set_selected(index as u32);
        self.list.scroll_to(index as u32, gtk::ListScrollFlags::NONE, None);
        true
    }

    /// The hash of the commit selected, if one is.
    pub fn selected_hash(&self) -> Option<String> {
        match self.shown.borrow().get(self.selection.selected() as usize) {
            Some(Entry::Row(item)) => Some(item.row.hash.clone()),
            _ => None,
        }
    }

    /// Selects a commit where it is, without scrolling to it and without telling the handler of `connect_picked`: the window keeps
    /// the selection it chose across a read. False when it is not shown.
    pub fn select_quiet(&self, hash: &str) -> bool {
        let Some(index) = self.position(hash) else { return false };
        if self.selection.selected() as usize != index {
            self.quiet.set(self.quiet.get() + 1);
            self.selection.set_selected(index as u32);
            self.quiet.set(self.quiet.get() - 1);
        }
        true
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
        self.views.borrow_mut().retain(|weak| match weak.upgrade() {
            Some(view) => {
                view.apply_focus(focus.as_ref());
                true
            }
            None => false,
        });
    }
}

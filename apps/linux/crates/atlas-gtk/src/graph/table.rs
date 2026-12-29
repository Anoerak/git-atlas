use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::buckets::local_offset;
use atlas_core::focus::BranchFocus;
use atlas_core::list_rows::{ListContext, ListRow, ViewOptions, build_list_rows, straight_through};
use atlas_core::{GraphData, RowLane};
use gtk::{gdk, gio, glib};

use super::commit_menu::{self, Commit, LocalBranch};
use super::row_view::{RowView, text};
use super::view_menu::Chips;
use super::{AUTHOR_WIDTH, AVATAR_SIZE, DATE_WIDTH, Entry, HASH_WIDTH, Handler, Item, MAX_WIDTH, RunItem, SepItem};
use crate::i18n::{tr, trc};
use crate::lock::Views;
use crate::menu;
use crate::pick::Pick;
use crate::splice::splice_store;

fn header(chips: &gtk::Widget) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).margin_start(12).margin_end(12).height_request(26).build();
    row.add_css_class("graph-header");
    let label = |width: i32, title: &str| {
        let label = text(width, title, &["dim-label", "heading"]);
        label.set_hexpand(width == 0);
        label
    };
    // The branches drawn and the view options sit at the end of the first cell, so that the columns after it keep their places.
    let first = gtk::Box::builder().spacing(8).hexpand(true).build();
    let title = label(0, &tr("Graph and subject").to_uppercase());
    title.set_hexpand(false);
    title.set_ellipsize(gtk::pango::EllipsizeMode::None);
    first.append(&title);
    first.append(chips);
    row.append(&first);
    row.append(&gtk::Box::builder().width_request(AVATAR_SIZE).build());
    row.append(&label(AUTHOR_WIDTH, &tr("Author").to_uppercase()));
    row.append(&label(HASH_WIDTH, &trc("column", "Commit").to_uppercase()));
    let date = label(DATE_WIDTH, &tr("Date").to_uppercase());
    date.set_xalign(1.0);
    row.append(&date);
    row
}

#[derive(Clone)]
pub struct GraphTable {
    widget: gtk::Widget,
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
    card: crate::hover::Cards,
    lister: Lister,
    chips: Chips,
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
    // The commits that are pinned, for the entry that pins or unpins.
    listing: Rc<RefCell<Listing>>,
    head_hash: Rc<RefCell<Option<String>>>,
    // The local branches and what they point at, for the entries that put a commit on one or move one.
    branches: Rc<RefCell<Vec<LocalBranch>>>,
}

impl MenuContext {
    // The highlight goes to the row the menu is about, as a press would put it.
    fn open(&self, parent: &gtk::Widget, hash: &str, at: Option<(f64, f64)>) {
        let pinned = self.listing.borrow().pinned.contains(hash);
        let found = self.shown.borrow().iter().enumerate().find_map(|(index, entry)| match entry {
            Entry::Row(item) if item.row.hash == hash && item.row.wip.is_none() => Some((
                index,
                Commit {
                    hash: item.row.hash.clone(),
                    subject: item.row.subject.clone(),
                    pinned,
                    is_merge: item.row.parents.len() > 1,
                    head_hash: self.head_hash.borrow().clone(),
                    branches: self.branches.borrow().clone(),
                },
            )),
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
    // Called when the locked commit changes: the commit locked is never folded into a run, so the list is made again.
    changed: Handler,
}

impl Lock {
    fn set(&self, hash: Option<&str>) {
        let before = self.hash.replace(hash.map(str::to_string));
        self.views.each(|view| view.mark_locked(hash));
        if before.as_deref() != hash {
            self.changed.call();
        }
    }

    fn tell(&self, hash: &str) {
        if let Some(f) = self.picked.borrow().as_ref() {
            f(hash);
        }
    }

    fn pick(&self, hash: &str) {
        self.set(Some(hash));
        self.tell(hash);
    }
}

/// How the list draws the commits that were read, and what it keeps apart from them: the commits pinned, which are never folded, and
/// the runs the user opened.
#[derive(Default)]
struct Listing {
    view: ViewOptions,
    pinned: HashSet<String>,
    expanded: HashSet<String>,
}

// What the highlight is on, to put it back on the same thing after the list is made again.
enum Place {
    Commit(String),
    Run(String),
}

/// Makes the entries of the list from the graph that was read, and puts them in the store.
#[derive(Clone)]
struct Lister {
    graph: Rc<RefCell<Option<GraphData>>>,
    listing: Rc<RefCell<Listing>>,
    locked: Rc<RefCell<Option<String>>>,
    store: gio::ListStore,
    shown: Rc<RefCell<Vec<Entry>>>,
    selection: gtk::SingleSelection,
}

impl Lister {
    fn entries(&self) -> Vec<Entry> {
        let graph = self.graph.borrow();
        let Some(graph) = graph.as_ref() else { return Vec::new() };
        let listing = self.listing.borrow();
        let context = ListContext {
            now: glib::real_time() / 1_000_000,
            selected: self.locked.borrow().clone(),
            head_hash: graph.head_hash.clone(),
            pinned: listing.pinned.clone(),
            expanded: listing.expanded.clone(),
        };
        let lane_count = graph.lane_count;
        let template = graph.rows.first().map(|row| (row.lane.column, row.lane.color));
        let list = build_list_rows(&graph.rows, &listing.view, &context, &local_offset);
        let mut entries: Vec<Entry> = list
            .into_iter()
            .map(|row| match row {
                ListRow::Commit(row) => {
                    let pinned = context.pinned.contains(&row.hash);
                    Entry::Row(Box::new(Item { row, lane_count, pinned }))
                }
                ListRow::Run { id, rows } => Entry::Run(Box::new(RunItem {
                    id,
                    hashes: rows.iter().map(|row| row.hash.clone()).collect(),
                    newest_time: rows[0].author_time,
                    lane: straight_through(&rows[0].lane),
                    lane_count,
                })),
                ListRow::Sep { label, count, segments } => {
                    let (column, color) = template.unwrap_or_default();
                    Entry::Sep(Box::new(SepItem {
                        label,
                        count,
                        lane: RowLane { column, color, merge: false, segments },
                        lane_count,
                    }))
                }
            })
            .collect();
        if graph.has_more {
            entries.push(Entry::More);
        }
        entries
    }

    fn place(&self) -> Option<Place> {
        let index = self.selection.selected();
        match self.shown.borrow().get(index as usize)? {
            Entry::Row(item) => Some(Place::Commit(item.row.hash.clone())),
            Entry::Run(run) => Some(Place::Run(run.id.clone())),
            _ => None,
        }
    }

    fn position_of(&self, place: &Place) -> Option<usize> {
        let shown = self.shown.borrow();
        let row =
            |hash: &str| shown.iter().position(|entry| matches!(entry, Entry::Row(item) if item.row.hash == hash));
        let run = |hash: &str| {
            shown
                .iter()
                .position(|entry| matches!(entry, Entry::Run(run) if run.hashes.iter().any(|each| each == hash)))
        };
        match place {
            Place::Commit(hash) => row(hash).or_else(|| run(hash)),
            // A run that was opened leaves its first commit where the run was.
            Place::Run(id) => {
                shown.iter().position(|entry| matches!(entry, Entry::Run(run) if run.id == *id)).or_else(|| row(id))
            }
        }
    }

    /// Makes the list again. The highlight stays on what it was on. False when nothing changed.
    fn rebuild(&self) -> bool {
        let before = self.place();
        let entries = self.entries();
        let changed = splice_store(&self.store, &mut self.shown.borrow_mut(), entries);
        if let Some(index) = changed.then(|| before.and_then(|place| self.position_of(&place))).flatten()
            && self.selection.selected() != index as u32
        {
            self.selection.set_selected(index as u32);
        }
        changed
    }

    /// Opens a folded run: its commits are drawn one by one from now on.
    fn expand(&self, id: &str) {
        self.listing.borrow_mut().expanded.insert(id.to_string());
        self.rebuild();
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
        let lock =
            Lock { hash: Rc::default(), views: views.clone(), picked: Rc::default(), changed: Handler::default() };
        let listing: Rc<RefCell<Listing>> = Rc::default();
        let lister = Lister {
            graph: Rc::default(),
            listing: listing.clone(),
            locked: lock.hash.clone(),
            store: store.clone(),
            shown: shown.clone(),
            selection: selection.clone(),
        };
        // Folding leaves the commit that is locked out of any run, so locking another one changes the list.
        lock.changed.set({
            let lister = lister.clone();
            move || {
                if lister.listing.borrow().view.collapse_runs {
                    lister.rebuild();
                }
            }
        });
        let menu = MenuContext {
            shown: shown.clone(),
            head: Rc::default(),
            selected: Rc::default(),
            chosen: Rc::default(),
            selection: selection.clone(),
            listing: listing.clone(),
            head_hash: Rc::default(),
            branches: Rc::default(),
        };
        let card = crate::hover::Cards::default();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup({
            let (views, show_more, menu, card) = (views.clone(), show_more.clone(), menu.clone(), card.clone());
            move |_, item| {
                if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                    let view = RowView::new(show_more.clone());
                    views.add(&view);
                    // The card of the commit the row shows when the pointer has rested on it; the uncommitted row has none.
                    let card = card.clone();
                    crate::hover::attach(&view, false, move |widget| {
                        let hash = widget.downcast_ref::<RowView>()?.hash();
                        if hash.is_empty() || hash == atlas_core::graph_model::WIP_HASH {
                            return None;
                        }
                        card.borrow().as_ref().and_then(|f| f(&hash))
                    });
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
                let (Some(view), Some(object)) =
                    (item.child().and_downcast::<RowView>(), item.item().and_downcast::<glib::BoxedAnyObject>())
                else {
                    return;
                };
                let entry = object.borrow::<Entry>();
                // The button that reads more commits and a heading are not commits: they are neither selected nor opened. A folded run
                // is opened by a press or Return.
                let is_row = matches!(*entry, Entry::Row(_) | Entry::Run(_));
                item.set_selectable(is_row);
                item.set_activatable(is_row);
                view.bind(&entry, glib::real_time() / 1_000_000, focus.borrow().as_ref());
                view.mark_locked(locked.borrow().as_deref());
            }
        });
        // A press on a commit, or Return on it, locks it; a press on the uncommitted row opens the Changes page.
        let list = gtk::ListView::builder().model(&selection).factory(&factory).single_click_activate(true).build();
        list.add_css_class("graph-list");
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let focus_label =
            gtk::Label::builder().xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).build();
        let clear =
            gtk::Button::builder().label(tr("Clear focus")).tooltip_text(tr("Show every commit again (Esc)")).build();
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
        let chips = Chips::new();
        column.append(&header(chips.widget().upcast_ref()));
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
        // P pins the highlighted commit, or takes its pin off, as on macOS.
        let pin_key = gtk::EventControllerKey::new();
        pin_key.connect_key_pressed({
            let (menu, selection) = (menu.clone(), selection.clone());
            move |_, key, _, state| {
                if key != gdk::Key::p
                    || state.intersects(
                        gdk::ModifierType::CONTROL_MASK
                            | gdk::ModifierType::ALT_MASK
                            | gdk::ModifierType::SUPER_MASK
                            | gdk::ModifierType::SHIFT_MASK,
                    )
                {
                    return glib::Propagation::Proceed;
                }
                let pick = match menu.shown.borrow().get(selection.selected() as usize) {
                    Some(Entry::Row(item)) if item.row.wip.is_none() => {
                        let hash = item.row.hash.clone();
                        if menu.listing.borrow().pinned.contains(&hash) {
                            Pick::UnpinCommit { hash }
                        } else {
                            Pick::PinCommit { hash, subject: item.row.subject.clone() }
                        }
                    }
                    _ => return glib::Propagation::Proceed,
                };
                let chosen = menu.chosen.borrow().clone();
                if let Some(chosen) = chosen {
                    chosen(pick);
                }
                glib::Propagation::Stop
            }
        });
        list.add_controller(pin_key);
        list.connect_activate({
            let (shown, open_changes, lock, lister) =
                (shown.clone(), open_changes.clone(), lock.clone(), lister.clone());
            move |_, position| {
                let entry = shown.borrow().get(position as usize).cloned();
                let pressed = match entry {
                    Some(Entry::Row(item)) => (item.row.wip.is_some(), item.row.hash.clone()),
                    Some(Entry::Run(run)) => return lister.expand(&run.id),
                    _ => return,
                };
                match pressed {
                    (true, _) => open_changes.call(),
                    (false, hash) => lock.pick(&hash),
                }
            }
        });
        let clamp = adw::Clamp::builder()
            .unit(adw::LengthUnit::Px)
            .maximum_size(MAX_WIDTH)
            .tightening_threshold(MAX_WIDTH)
            .child(&column)
            .build();
        GraphTable {
            widget: clamp.upcast(),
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
            card,
            lister,
            chips,
        }
    }

    /// Called with the branches the user picked in the header: the graph is read again with them.
    pub fn connect_branches(&self, f: impl Fn(atlas_core::graph_filter::BranchFilter) + 'static) {
        self.chips.connect_changed(f);
    }

    /// The names the list of branches in the header offers, and the filter in force.
    pub fn set_branches(
        &self,
        branches: Vec<String>,
        remotes: Vec<String>,
        filter: &atlas_core::graph_filter::BranchFilter,
    ) {
        self.chips.set(branches, remotes, filter);
    }

    /// Called with what the user chose in the menu of a commit.
    /// Called with the hash of a commit whose card is to rise; gives the card.
    pub fn connect_card(&self, f: impl Fn(&str) -> Option<gtk::Widget> + 'static) {
        *self.card.borrow_mut() = Some(Box::new(f));
    }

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

    /// The local branches the menu of a commit offers to put a commit on or to move.
    pub fn set_menu_branches(&self, refs: &atlas_core::RefsData) {
        let branches = refs
            .branches
            .iter()
            .map(|record| LocalBranch { name: record.name.clone(), tip: record.hash.clone() })
            .collect();
        self.menu.branches.replace(branches);
    }

    /// Shows these rows. Only the rows that differ from the ones shown are replaced.
    pub fn set(&self, graph: &GraphData) {
        self.menu.head.replace(graph.head_name.clone());
        self.menu.head_hash.replace(graph.head_hash.clone());
        self.lister.graph.replace(Some(graph.clone()));
        #[cfg_attr(not(debug_assertions), allow(unused_variables))]
        let changed = self.lister.rebuild();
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
        let read =
            self.lister.graph.borrow().as_ref().is_some_and(|graph| graph.rows.iter().any(|row| row.hash == hash));
        if !read {
            return false;
        }
        // The commit locked is never inside a run, so locking it first opens the run it was in, and the list has its place.
        self.lock.set(Some(hash));
        let Some(index) = self.position(hash) else { return false };
        self.selection.set_selected(index as u32);
        self.list.scroll_to(index as u32, gtk::ListScrollFlags::NONE, None);
        self.lock.tell(hash);
        true
    }

    /// How the list draws the commits: folded runs and headings. The list is made again at once.
    pub fn set_view(&self, view: ViewOptions) {
        if self.lister.listing.borrow().view == view {
            return;
        }
        self.lister.listing.borrow_mut().view = view;
        self.lister.rebuild();
    }

    /// The commits that are pinned: a pinned commit stays out of a run and shows a pin.
    pub fn set_pinned(&self, pinned: HashSet<String>) {
        if self.lister.listing.borrow().pinned == pinned {
            return;
        }
        self.lister.listing.borrow_mut().pinned = pinned;
        self.lister.rebuild();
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

//! The Changes page: the files that differ from the last commit in four groups, as a folder tree or a flat list, and under them
//! the diff of the file that was opened. The diff follows its file when the status is read again.

pub mod chip;
mod entries;
mod file_menu;
pub(crate) mod placement;
pub(crate) mod row;
pub mod staging;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::diff_model::{ChangeGroup, DiffTarget, FileDiff, change_count, refresh_target};
use atlas_core::file_tree::{build_file_tree, dir_paths};
use atlas_core::status::ParsedStatus;
use atlas_core::worktree_actions::DiscardTarget;
use entries::{Closed, Entry, Mode, entries, folder_key};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::commit_box::CommitBox;
use crate::cursor::Cursor;
use crate::diff::DiffPanel;
use crate::graph::MAX_WIDTH;
use crate::i18n::tr;
use crate::lock::Marks;
use crate::menu;
use crate::panels::Panel;
use crate::settings::{self, FileView};
use crate::splice::splice_store;
use placement::{LIST_MIN, PANEL_MIN, Placement};
use staging::Ask;
pub use staging::Request;

type Callback = Rc<RefCell<Option<Box<dyn Fn(&DiffTarget)>>>>;
type StageCallback = Rc<RefCell<Option<Box<dyn Fn(Request)>>>>;
type DiscardCallback = Rc<RefCell<Option<Box<dyn Fn(Vec<DiscardTarget>)>>>>;

#[derive(Clone)]
pub struct ChangesPage(Rc<Inner>);

struct Inner {
    widget: gtk::Paned,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    stack: gtk::Stack,
    panel: DiffPanel,
    shown: RefCell<Vec<Entry>>,
    mode: Cell<Mode>,
    // Closes or opens every folder; its words say which, and it is hidden in the flat list.
    fold_all: gtk::Button,
    closed: RefCell<Closed>,
    status: RefCell<ParsedStatus>,
    // The file whose diff is open, as the status lists it now.
    current: RefCell<Option<DiffTarget>>,
    open: Callback,
    commit: CommitBox,
    // What the buttons on the rows ask for, and whom the resulting request goes to.
    asks: staging::Callback,
    stage: StageCallback,
    discard: DiscardCallback,
    placement: Placement,
    // The highlighted file, kept by its key across the rows being replaced. The lock is `current`: the file whose diff is open.
    cursor: Rc<Cursor>,
    marks: Marks,
    locked: Rc<RefCell<Option<String>>>,
    // A file that moved to another group is scrolled to once the rows have been laid out.
    reveal: Cell<bool>,
    // The group or folder row (see `fold_key_of`) that gets the keyboard back once the rows have been laid out.
    refocus: RefCell<Option<String>>,
}

// A file of a group, as one string: the same path is in two groups when it is staged and changed again.
fn file_key(group: ChangeGroup, path: &str) -> String {
    format!("{}\t{path}", group.title())
}

// A group or a folder row, as one string: the row that has the keyboard stays there when the list is built again.
fn fold_key_of(entry: &Entry) -> Option<String> {
    match entry {
        Entry::Group { group, .. } => Some(format!("group|{}", group.title())),
        Entry::Dir { group, path, .. } => Some(format!("dir|{}", folder_key(*group, path))),
        Entry::File { .. } => None,
    }
}

fn key_of(entry: &Entry) -> Option<String> {
    match entry {
        Entry::File { group, file, .. } => Some(file_key(*group, &file.path)),
        _ => None,
    }
}

fn toolbar(fold_all: &gtk::Button, tree: &gtk::ToggleButton, list: &gtk::ToggleButton) -> gtk::Box {
    let bar = gtk::Box::builder().margin_start(12).margin_end(12).spacing(8).build();
    bar.add_css_class("changes-bar");
    bar.append(&gtk::Box::builder().hexpand(true).build());
    bar.append(fold_all);
    let modes = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
    modes.append(tree);
    modes.append(list);
    bar.append(&modes);
    bar
}

impl ChangesPage {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let asks = staging::Callback::default();
        let (marks, locked, cursor) = (Marks::default(), Rc::<RefCell<Option<String>>>::default(), Cursor::new());
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_bind({
            let (asks, marks, locked) = (asks.clone(), marks.clone(), locked.clone());
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
                let entry = object.borrow::<Entry>();
                // Headers and folders fold when pressed; only a file is selected, and a press or Return locks it.
                item.set_selectable(matches!(*entry, Entry::File { .. }));
                let line = row::build(&entry, &asks);
                let child: gtk::Widget = match key_of(&entry) {
                    Some(key) => marks.frame(&line, &key, locked.borrow().as_deref()).upcast(),
                    None => line.upcast(),
                };
                item.set_child(Some(&child));
            }
        });
        let list = gtk::ListView::builder().model(&selection).factory(&factory).single_click_activate(true).build();
        list.add_css_class("changes-list");
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let clamp = adw::Clamp::builder()
            .unit(adw::LengthUnit::Px)
            .maximum_size(MAX_WIDTH)
            .tightening_threshold(MAX_WIDTH)
            .child(&scroller)
            .build();
        let none = adw::StatusPage::builder()
            .icon_name("object-select-symbolic")
            .title(tr("No changes"))
            .description(tr("The working tree matches the last commit."))
            .build();
        let stack = gtk::Stack::builder().vexpand(true).build();
        stack.add_named(&clamp, Some("list"));
        stack.add_named(&none, Some("none"));
        stack.set_visible_child_name("none");

        let view = settings::shared().file_view();
        let tree = gtk::ToggleButton::builder().label(tr("Tree")).active(true).build();
        let flat = gtk::ToggleButton::builder().label(tr("List")).group(&tree).build();
        if view == FileView::List {
            flat.set_active(true);
        }
        let commit = CommitBox::new();
        stack.set_size_request(-1, LIST_MIN);
        let top = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let fold_all = gtk::Button::builder()
            .label(tr("Collapse all"))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .tooltip_text(tr("Closes every folder, or opens them all when none is open"))
            .build();
        top.append(&toolbar(&fold_all, &tree, &flat));
        top.append(&stack);
        top.append(commit.widget());

        let panel = DiffPanel::new();
        panel.widget().set_size_request(-1, PANEL_MIN);
        panel.widget().set_visible(false);
        let widget = gtk::Paned::builder()
            .orientation(gtk::Orientation::Vertical)
            .start_child(&top)
            .end_child(panel.widget())
            .resize_start_child(true)
            .resize_end_child(false)
            .shrink_start_child(false)
            .shrink_end_child(false)
            .wide_handle(true)
            .build();

        let placement = Placement::new(&widget, top.upcast_ref(), panel.widget());
        let page = ChangesPage(Rc::new(Inner {
            widget,
            store,
            selection,
            list: list.clone(),
            stack,
            panel,
            shown: RefCell::default(),
            mode: Cell::new(if view == FileView::List { Mode::List } else { Mode::Tree }),
            fold_all,
            closed: RefCell::default(),
            status: RefCell::default(),
            current: RefCell::default(),
            open: Rc::default(),
            commit,
            asks,
            stage: Rc::default(),
            discard: Rc::default(),
            placement,
            cursor,
            marks,
            locked,
            reveal: Cell::new(false),
            refocus: RefCell::default(),
        }));
        page.wire(&list, &tree, &flat);
        page
    }

    fn wire(&self, list: &gtk::ListView, tree: &gtk::ToggleButton, flat: &gtk::ToggleButton) {
        let inner = &self.0;
        // The choice is shared by every window and kept: this page follows a change made in another one or in Settings.
        let id = Cell::new(Some(settings::shared().connect_file_view_notify({
            let (tree, flat) = (tree.clone(), flat.clone());
            move |settings| match settings.file_view() {
                FileView::List => flat.set_active(true),
                FileView::Tree => tree.set_active(true),
            }
        })));
        inner.widget.connect_destroy(move |_| {
            if let Some(id) = id.take() {
                settings::shared().disconnect(id);
            }
        });
        list.connect_activate({
            let page = self.clone();
            move |_, position| page.activate(position)
        });
        // The arrow keys and the pointer only highlight a file; a press, or Return, opens it, and that locks it.
        inner.cursor.watch(&inner.selection, {
            let weak = Rc::downgrade(&self.0);
            move |position| {
                weak.upgrade().and_then(|inner| inner.shown.borrow().get(position as usize).and_then(key_of))
            }
        });
        inner.fold_all.connect_clicked({
            let page = self.clone();
            move |_| {
                let any_open =
                    page.0.shown.borrow().iter().any(|entry| matches!(entry, Entry::Dir { folded: false, .. }));
                page.fold_all(any_open);
            }
        });
        flat.connect_toggled({
            let page = self.clone();
            move |button| {
                let list = button.is_active();
                page.0.mode.set(if list { Mode::List } else { Mode::Tree });
                page.rebuild();
                let (settings, view) = (settings::shared(), if list { FileView::List } else { FileView::Tree });
                if settings.file_view() != view {
                    settings.set_file_view(view);
                    if let Err(message) = settings.save() {
                        eprintln!("git-atlas: could not save the settings: {message}");
                    }
                }
            }
        });
        inner.panel.connect_close({
            let page = self.clone();
            move || page.close()
        });
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let page = self.clone();
            move |_, key, _, _| {
                if key == gdk::Key::Escape && page.0.current.borrow().is_some() {
                    page.close();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        });
        inner.widget.add_controller(keys);
        *inner.asks.borrow_mut() = Some(Box::new({
            let page = self.clone();
            move |ask| page.resolve(ask)
        }));
        // S stages and U unstages the selected file, while the list has the keyboard.
        let letters = gtk::EventControllerKey::new();
        letters.connect_key_pressed({
            let page = self.clone();
            move |_, key, _, state| {
                if state.intersects(
                    gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK,
                ) {
                    return glib::Propagation::Proceed;
                }
                let stage = match key {
                    gdk::Key::s | gdk::Key::S => true,
                    gdk::Key::u | gdk::Key::U => false,
                    _ => return glib::Propagation::Proceed,
                };
                page.stage_selected(stage);
                glib::Propagation::Stop
            }
        });
        list.add_controller(letters);
        // Menu or Shift+F10 opens the menu of the highlighted file, at its row.
        menu::on_menu_key(list, {
            let page = self.clone();
            move || page.open_menu()
        });
    }

    fn open_menu(&self) {
        let inner = &self.0;
        // A folder is never highlighted, so a folder row that has the keyboard comes first: a file highlighted earlier stays selected.
        if let Some((group, path, row)) = self.folder_with_focus() {
            let folded = inner.closed.borrow().folders.contains(&folder_key(group, &path));
            return file_menu::open_folder(&row, group, &path, folded, &inner.asks, None);
        }
        let entry = inner.shown.borrow().get(inner.selection.selected() as usize).cloned();
        if let (Some(Entry::File { group, file, .. }), Some(row)) = (entry, menu::selected_row(&inner.list)) {
            file_menu::open(&row, group, &file, &inner.asks, None);
        }
    }

    fn folder_with_focus(&self) -> Option<(ChangeGroup, String, gtk::Widget)> {
        let mut child = self.0.list.first_child();
        while let Some(holder) = child {
            if holder.state_flags().intersects(gtk::StateFlags::FOCUSED | gtk::StateFlags::FOCUS_WITHIN) {
                let row = holder.first_child()?;
                let rest = row.widget_name().strip_prefix(row::FOLDER_PREFIX)?.to_string();
                let (title, path) = rest.split_once('\t')?;
                let group = ChangeGroup::ALL.into_iter().find(|group| group.title() == title)?;
                return Some((group, path.to_string(), row));
            }
            child = holder.next_sibling();
        }
        None
    }

    /// Called with what the person stages or unstages: the buttons on the rows and S and U end here.
    pub fn connect_stage(&self, f: impl Fn(Request) + 'static) {
        *self.0.stage.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the files the person asked to throw away, which the window asks about before it runs anything.
    pub fn connect_discard(&self, f: impl Fn(Vec<DiscardTarget>) + 'static) {
        *self.0.discard.borrow_mut() = Some(Box::new(f));
    }

    pub fn commit_box(&self) -> &CommitBox {
        &self.0.commit
    }

    /// Puts the keyboard on the files.
    pub fn focus_list(&self) {
        self.0.list.grab_focus();
    }

    /// The panel under the list, which is there while the diff of a file is open: a key enters it and closes it.
    pub fn bottom_panel(&self) -> Panel {
        let (shown, page) = (self.clone(), self.clone());
        Panel::with_body(
            self.0.panel.widget(),
            move || shown.0.panel.widget().is_visible(),
            move |on| {
                if !on {
                    page.close();
                }
            },
        )
    }

    fn resolve(&self, ask: Ask) {
        let request = match ask {
            Ask::File(group, file) => Some(staging::toggle(group, &file)),
            Ask::Group(group) => staging::all(group, group.files(&self.0.status.borrow())),
            Ask::Folder(group, path) => {
                staging::all(group, &staging::in_folder(group.files(&self.0.status.borrow()), &path))
            }
            Ask::DiscardFile(group, file) => return self.send_discard(staging::discard_targets(group, &[file])),
            Ask::DiscardGroup(group) => {
                return self.send_discard(staging::discard_targets(group, group.files(&self.0.status.borrow())));
            }
            Ask::DiscardFolder(group, path) => {
                return self.send_discard(staging::discard_targets(
                    group,
                    &staging::in_folder(group.files(&self.0.status.borrow()), &path),
                ));
            }
            Ask::Fold(group, path) => return self.toggle_folder(group, &path),
            Ask::FoldAll(close) => return self.fold_all(close),
        };
        if let Some(request) = request.filter(|request| !request.paths.is_empty()) {
            self.send(request);
        }
    }

    fn toggle_folder(&self, group: ChangeGroup, path: &str) {
        self.0.refocus.replace(Some(format!("dir|{}", folder_key(group, path))));
        let key = folder_key(group, path);
        {
            let mut closed = self.0.closed.borrow_mut();
            if !closed.folders.remove(&key) {
                closed.folders.insert(key);
            }
        }
        self.rebuild();
    }

    /// Closes the folders of every group, or opens them all. Folders that are not on screen now are counted too.
    fn fold_all(&self, close: bool) {
        {
            let status = self.0.status.borrow();
            let mut closed = self.0.closed.borrow_mut();
            if !close {
                closed.folders.clear();
            }
            for group in ChangeGroup::ALL.into_iter().filter(|_| close) {
                closed.folders.extend(
                    dir_paths(&build_file_tree(group.files(&status))).iter().map(|path| folder_key(group, path)),
                );
            }
        }
        self.rebuild();
    }

    fn send_discard(&self, targets: Vec<DiscardTarget>) {
        if targets.is_empty() {
            return;
        }
        if let Some(f) = self.0.discard.borrow().as_ref() {
            f(targets);
        }
    }

    fn send(&self, request: Request) {
        if let Some(f) = self.0.stage.borrow().as_ref() {
            f(request);
        }
    }

    fn stage_selected(&self, stage: bool) {
        let entry = self.0.shown.borrow().get(self.0.selection.selected() as usize).cloned();
        if let Some(Entry::File { group, file, .. }) = entry
            && let Some(request) = staging::by_key(group, &file, stage)
        {
            self.send(request);
        }
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Called with the file the user opened, to read its diff. `diff_ready` brings the answer back.
    pub fn connect_open(&self, f: impl Fn(&DiffTarget) + 'static) {
        *self.0.open.borrow_mut() = Some(Box::new(f));
    }

    /// The file whose diff is open, if any.
    pub fn current(&self) -> Option<DiffTarget> {
        self.0.current.borrow().clone()
    }

    /// The status as it is now. An open diff stays on its file, in whichever group the file is in, and closes when the file has no
    /// change left.
    pub fn set_status(&self, status: &ParsedStatus) {
        if *self.0.status.borrow() == *status {
            return;
        }
        self.0.status.replace(status.clone());
        self.0.commit.set_status(status);
        let before = self.current_key();
        let followed =
            self.0.current.borrow().as_ref().map(|current| (current.group(), refresh_target(status, current)));
        let mut moved = false;
        match followed {
            Some((group, Some(target))) => {
                moved = target.group() != group;
                self.0.current.replace(Some(target));
            }
            Some((_, None)) => self.hide_panel(),
            None => {}
        }
        // A highlight on the open file goes with it to the group it moved to.
        let after = self.current_key();
        if before != after && self.0.cursor.key() == before {
            self.0.cursor.set(after);
        }
        self.mark_current();
        self.0.stack.set_visible_child_name(if change_count(status) == 0 { "none" } else { "list" });
        // A file that moved to another group may be out of sight; a refresh that moved nothing leaves the scrolling alone.
        self.0.reveal.set(moved);
        self.rebuild();
    }

    fn current_key(&self) -> Option<String> {
        let current = self.0.current.borrow();
        let target = current.as_ref()?;
        Some(file_key(target.group()?, &target.file().path))
    }

    // The border goes on the row of the open file.
    fn mark_current(&self) {
        let key = self.current_key();
        self.0.locked.replace(key.clone());
        self.0.marks.lock(key.as_deref());
    }

    fn restore_cursor(&self) {
        let shown = self.0.shown.borrow();
        self.0
            .cursor
            .restore(&self.0.selection, |key| shown.iter().position(|entry| key_of(entry).as_deref() == Some(key)));
    }

    fn position_of_current(&self) -> Option<usize> {
        let current = self.0.current.borrow();
        let target = current.as_ref()?;
        self.0.shown.borrow().iter().position(|entry| matches!(entry, Entry::File { group, file, .. } if Some(*group) == target.group() && file.path == target.file().path))
    }

    /// The diff that was asked for. It is dropped when the panel moved on to another file meanwhile.
    pub fn diff_ready(&self, target: &DiffTarget, result: Result<FileDiff, String>) {
        if self.0.current.borrow().as_ref() == Some(target) {
            self.0.panel.show(target, result);
        }
    }

    fn rebuild(&self) {
        let list = entries(&self.0.status.borrow(), self.0.mode.get(), &self.0.closed.borrow());
        // The selection model reports its own adjustment to the changed rows from inside the splice, and GTK adjusts the selection
        // and the focus again when it lays the rows out, after this call: until then no selection counts as the user's, and once
        // the layout is done the highlight is put on its file again.
        self.0.cursor.hush();
        let any_open = list.iter().any(|entry| matches!(entry, Entry::Dir { folded: false, .. }));
        self.0.fold_all.set_visible(
            self.0.mode.get() == Mode::Tree && list.iter().any(|entry| matches!(entry, Entry::Dir { .. })),
        );
        self.0.fold_all.set_label(&if any_open { tr("Collapse all") } else { tr("Expand all") });
        splice_store(&self.0.store, &mut self.0.shown.borrow_mut(), list);
        self.restore_cursor();
        let page = self.clone();
        glib::idle_add_local_once(move || {
            page.restore_cursor();
            if page.0.reveal.replace(false)
                && let Some(index) = page.position_of_current()
            {
                page.0.list.scroll_to(index as u32, gtk::ListScrollFlags::NONE, None);
            }
            let key = page.0.refocus.take();
            let at = key.and_then(|key| {
                page.0.shown.borrow().iter().position(|entry| fold_key_of(entry).as_deref() == Some(&key))
            });
            if let Some(index) = at {
                page.0.list.scroll_to(index as u32, gtk::ListScrollFlags::FOCUS, None);
            }
            page.0.cursor.unhush();
        });
    }

    fn activate(&self, position: u32) {
        let entry = self.0.shown.borrow().get(position as usize).cloned();
        match entry {
            Some(Entry::Group { group, open, .. }) => {
                self.0.refocus.replace(Some(format!("group|{}", group.title())));
                let mut closed = self.0.closed.borrow_mut();
                if open {
                    closed.groups.insert(group.title());
                } else {
                    closed.groups.remove(group.title());
                }
                drop(closed);
                self.rebuild();
            }
            Some(Entry::Dir { group, path, .. }) => self.toggle_folder(group, &path),
            Some(Entry::File { group, file, .. }) => self.open_file(group.target(file)),
            None => {}
        }
    }

    fn open_file(&self, target: DiffTarget) {
        // Pressing the file that is open changes nothing.
        if self.0.current.borrow().as_ref() == Some(&target) && self.0.panel.widget().is_visible() {
            return;
        }
        self.0.current.replace(Some(target.clone()));
        self.mark_current();
        self.0.placement.show();
        self.0.panel.reading(&target);
        if let Some(f) = self.0.open.borrow().as_ref() {
            f(&target);
        }
    }

    fn close(&self) {
        self.0.current.take();
        self.hide_panel();
        self.mark_current();
    }

    fn hide_panel(&self) {
        self.0.placement.hide();
        self.0.panel.forget();
    }
}

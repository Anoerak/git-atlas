//! The Compare page: two refs, the commits only one of them has, the files that differ and what a merge of one into the other would do.
//! A file opens its diff under the list, as on the Changes page; the file that is open is the one with the border.

mod header;
mod rows;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use atlas_core::compare_model::{CompareData, MergePreview, merge_banner};
use atlas_core::diff_model::{DiffTarget, FileDiff};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use rows::{Row, rows};

pub use header::Choice;
use header::Header;

use crate::changes::placement::{LIST_MIN, PANEL_MIN, Placement};
use crate::changes::row::{dir_row, plain_file_row};
use crate::commit_line::{self, Who};
use crate::cursor::Cursor;
use crate::details::files::{Line, folder_key};
use crate::diff::DiffPanel;
use crate::graph::MAX_WIDTH;
use crate::i18n::tr;
use crate::lock::Marks;
use crate::menu::{self, Item, Sections};
use crate::panels::{Panel, focus_first_row};
use crate::settings::{self, FileView};
use crate::splice::splice_store;

type Open = RefCell<Option<Box<dyn Fn(&DiffTarget)>>>;
type Reveal = RefCell<Option<Box<dyn Fn(String)>>>;

#[derive(Clone)]
pub struct ComparePage(Rc<Inner>);

struct Inner {
    widget: gtk::Paned,
    header: Rc<Header>,
    stack: gtk::Stack,
    message: adw::StatusPage,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    panel: DiffPanel,
    placement: Placement,
    shown: RefCell<Vec<Row>>,
    data: RefCell<Option<CompareData>>,
    conflicts: RefCell<Vec<String>>,
    view: Cell<FileView>,
    folded: RefCell<HashSet<String>>,
    // The file whose diff is open: the lock.
    current: RefCell<Option<DiffTarget>>,
    cursor: Rc<Cursor>,
    marks: Marks,
    locked: Rc<RefCell<Option<String>>>,
    open: Open,
    reveal: Reveal,
}

fn key_of(row: &Row) -> Option<String> {
    match row {
        Row::Commit(commit) => Some(format!("c\t{}", commit.hash)),
        Row::Line { line: Line::File { file, .. }, .. } => Some(file_key(&file.path)),
        _ => None,
    }
}

fn file_key(path: &str) -> String {
    format!("f\t{path}")
}

fn section(title: &str, detail: &str) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).margin_start(14).margin_end(14).margin_top(10).margin_bottom(4).build();
    row.append(
        &gtk::Label::builder()
            .label(title)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["commit-files-title"])
            .build(),
    );
    row.append(&gtk::Label::builder().label(detail).css_classes(["dim-label"]).build());
    row
}

fn note(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .margin_start(14)
        .margin_end(14)
        .margin_top(4)
        .margin_bottom(6)
        .css_classes(["dim-label"])
        .build()
}

fn commit_row(commit: &atlas_core::commit::CommitRecord) -> gtk::Box {
    let row = gtk::Box::builder().spacing(10).margin_start(14).margin_end(14).margin_top(4).margin_bottom(4).build();
    let avatar = atlas_core::avatar_key::avatar_key(&commit.author_email);
    let who = Who { name: &commit.author_name, avatar: &avatar, hash: &commit.hash, time: commit.author_time };
    row.append(&commit_line::avatar(&who));
    row.append(
        &gtk::Label::builder()
            .label(&commit.subject)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build(),
    );
    commit_line::tail(&row, &who);
    row
}

impl ComparePage {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let factory = gtk::SignalListItemFactory::new();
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
        let message = adw::StatusPage::builder().icon_name(crate::icons::COMPARE).build();
        let stack = gtk::Stack::builder().vexpand(true).build();
        stack.add_named(&clamp, Some("list"));
        stack.add_named(&message, Some("message"));
        stack.set_size_request(-1, LIST_MIN);

        let view = settings::shared().file_view();
        let header = Header::new(view, |view| {
            let settings = settings::shared();
            if settings.file_view() != view {
                settings.set_file_view(view);
                if let Err(message) = settings.save() {
                    eprintln!("git-atlas: could not save the settings: {message}");
                }
            }
        });
        let top = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        top.append(header.widget());
        top.append(&stack);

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
        let page = ComparePage(Rc::new(Inner {
            widget,
            header,
            stack,
            message,
            store,
            selection,
            list: list.clone(),
            panel,
            placement,
            shown: RefCell::default(),
            data: RefCell::default(),
            conflicts: RefCell::default(),
            view: Cell::new(view),
            folded: RefCell::default(),
            current: RefCell::default(),
            cursor: Cursor::new(),
            marks: Marks::default(),
            locked: Rc::default(),
            open: RefCell::default(),
            reveal: RefCell::default(),
        }));
        page.wire(&factory);
        page.prompt();
        page
    }

    fn wire(&self, factory: &gtk::SignalListItemFactory) {
        let inner = &self.0;
        let weak = Rc::downgrade(&self.0);
        let (marks, locked) = (inner.marks.clone(), inner.locked.clone());
        factory.connect_bind({
            let weak = weak.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
                let row = object.borrow::<Row>().clone();
                // Only a commit and a file take the highlight; a folder folds when pressed.
                item.set_selectable(key_of(&row).is_some());
                item.set_activatable(matches!(row, Row::Commit(_) | Row::Line { .. }));
                let child: gtk::Widget = match &row {
                    Row::Section { title, detail } => section(title, detail).upcast(),
                    Row::Note(text) => note(text).upcast(),
                    Row::Commit(commit) => commit_row(commit).upcast(),
                    Row::Line { line: Line::Dir { name, depth, folded, additions, deletions, .. }, .. } => {
                        dir_row(name, *depth, *folded, *additions, *deletions).upcast()
                    }
                    Row::Line { line: Line::File { file, depth, tree }, conflict } => {
                        let line = plain_file_row(file, *depth, *tree);
                        if *conflict {
                            line.append(&gtk::Label::builder().label("conflict").css_classes(["error"]).build());
                        }
                        marks.frame(&line, &file_key(&file.path), locked.borrow().as_deref()).upcast()
                    }
                };
                if key_of(&row).is_some() {
                    let (weak, parent) = (weak.clone(), child.clone());
                    menu::on_right_click(&child, move |x, y| {
                        if let Some(inner) = weak.upgrade() {
                            menu::show(&parent, ComparePage(inner).sections(&row, &parent), Some((x, y)));
                        }
                    });
                }
                item.set_child(Some(&child));
            }
        });
        inner.list.connect_activate({
            let page = self.clone();
            move |_, position| page.activate(position)
        });
        inner.cursor.watch(&inner.selection, {
            let weak = weak.clone();
            move |position| {
                weak.upgrade().and_then(|inner| inner.shown.borrow().get(position as usize).and_then(key_of))
            }
        });
        menu::on_menu_key(&inner.list, {
            let page = self.clone();
            move || page.open_menu()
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
        // The choice is shared by every window and kept: this page follows a change made in another one or in Settings.
        let id = Cell::new(Some(settings::shared().connect_file_view_notify({
            let weak = weak.clone();
            move |settings| {
                if let Some(inner) = weak.upgrade() {
                    ComparePage(inner).set_view(settings.file_view());
                }
            }
        })));
        inner.widget.connect_destroy(move |_| {
            if let Some(id) = id.take() {
                settings::shared().disconnect(id);
            }
        });
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Called with the choice every time the person changes a ref or the way the files are listed, and when a menu sets it.
    pub fn connect_changed(&self, f: impl Fn(Choice) + 'static) {
        self.0.header.connect_changed(f);
    }

    /// Called with the file that was pressed, as the target its diff is read for.
    pub fn connect_open(&self, f: impl Fn(&DiffTarget) + 'static) {
        *self.0.open.borrow_mut() = Some(Box::new(f));
    }

    /// Called with the hash of a commit that should be shown in the graph.
    pub fn connect_reveal(&self, f: impl Fn(String) + 'static) {
        *self.0.reveal.borrow_mut() = Some(Box::new(f));
    }

    pub fn choice(&self) -> Choice {
        self.0.header.choice()
    }

    pub fn set_choice(&self, choice: &Choice) {
        self.0.header.set_choice(choice);
    }

    /// The refs the two drop-downs offer.
    pub fn set_names(&self, names: &[String]) {
        self.0.header.set_names(names);
    }

    pub fn set_busy(&self, busy: bool) {
        self.0.header.set_busy(busy);
    }

    /// Puts the keyboard on the first ref, or on the list when there is one.
    pub fn focus(&self) -> bool {
        if self.0.data.borrow().is_some() { self.focus_list() } else { self.0.header.focus() }
    }

    pub fn focus_list(&self) -> bool {
        focus_first_row(&self.0.list, &self.0.selection, |object| {
            object.downcast_ref::<glib::BoxedAnyObject>().is_some_and(|boxed| key_of(&boxed.borrow::<Row>()).is_some())
        })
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

    /// Nothing to compare yet: two refs are to be chosen.
    pub fn prompt(&self) {
        self.say(&tr("Choose two refs"), &tr("Pick a base and a branch, tag or commit to compare with it. Right-click a branch or a commit and choose Compare to start from there."));
    }

    /// The two refs could not be compared.
    pub fn fail(&self, reason: &str) {
        self.say(&tr("These refs cannot be compared"), reason);
    }

    fn say(&self, title: &str, text: &str) {
        let inner = &self.0;
        inner.data.take();
        inner.conflicts.take();
        inner.header.set_banner(None, &[]);
        inner.message.set_title(title);
        inner.message.set_description(Some(text));
        inner.stack.set_visible_child_name("message");
        self.close();
        inner.cursor.set(None);
        inner.shown.borrow_mut().clear();
        inner.store.remove_all();
    }

    /// The two refs as they are now. An open diff stays on its file while the file still differs, and closes when it does not.
    pub fn show(&self, data: CompareData, preview: Option<MergePreview>) {
        let inner = &self.0;
        let conflicts = preview.as_ref().map(|preview| preview.conflicts.clone()).unwrap_or_default();
        inner.header.set_banner(preview.as_ref().and_then(merge_banner).as_ref(), &conflicts);
        let range = data.range();
        let open = inner.current.borrow().as_ref().map(|target| target.file().path.clone());
        let follow = open.and_then(|path| data.files.iter().find(|file| file.path == path).cloned());
        inner.conflicts.replace(conflicts);
        inner.data.replace(Some(data));
        inner.stack.set_visible_child_name("list");
        self.rebuild();
        match (follow, range) {
            (Some(file), Some((base, head))) => self.open_file(DiffTarget::Range { base, head, file }, true),
            _ => self.close(),
        }
    }

    /// The diff that was asked for. It is dropped when the panel moved on to another file meanwhile.
    pub fn diff_ready(&self, target: &DiffTarget, result: Result<FileDiff, String>) {
        if self.0.current.borrow().as_ref() == Some(target) {
            self.0.panel.show(target, result);
        }
    }

    fn set_view(&self, view: FileView) {
        self.0.header.show_view(view);
        if self.0.view.replace(view) != view {
            self.rebuild();
        }
    }

    fn rebuild(&self) {
        let inner = &self.0;
        let Some(data) = inner.data.borrow().clone() else { return };
        let list = rows(&data, inner.view.get(), &inner.folded.borrow(), &inner.conflicts.borrow());
        // GTK adjusts the selection when the rows change and again when it lays them out: until then no selection counts as the
        // person's, and the highlight is put back on its row.
        inner.cursor.hush();
        splice_store(&inner.store, &mut inner.shown.borrow_mut(), list);
        self.restore_cursor();
        self.mark_current();
        let page = self.clone();
        glib::idle_add_local_once(move || {
            page.restore_cursor();
            page.0.cursor.unhush();
        });
    }

    fn restore_cursor(&self) {
        let shown = self.0.shown.borrow();
        self.0
            .cursor
            .restore(&self.0.selection, |key| shown.iter().position(|row| key_of(row).as_deref() == Some(key)));
    }

    // The border goes on the row of the open file.
    fn mark_current(&self) {
        let key = self.0.current.borrow().as_ref().map(|target| file_key(&target.file().path));
        self.0.locked.replace(key.clone());
        self.0.marks.lock(key.as_deref());
    }

    fn activate(&self, position: u32) {
        let row = self.0.shown.borrow().get(position as usize).cloned();
        match row {
            Some(Row::Commit(commit)) => self.show_in_graph(&commit.hash),
            Some(Row::Line { line: Line::Dir { path, .. }, .. }) => {
                let key = folder_key(&path);
                let mut folded = self.0.folded.borrow_mut();
                if !folded.remove(&key) {
                    folded.insert(key);
                }
                drop(folded);
                self.rebuild();
            }
            Some(Row::Line { line: Line::File { file, .. }, .. }) => {
                let Some((base, head)) = self.0.data.borrow().as_ref().and_then(CompareData::range) else { return };
                self.open_file(DiffTarget::Range { base, head, file }, false);
            }
            _ => {}
        }
    }

    fn show_in_graph(&self, hash: &str) {
        if let Some(f) = self.0.reveal.borrow().as_ref() {
            f(hash.to_string());
        }
    }

    fn open_file(&self, target: DiffTarget, again: bool) {
        // Pressing the file that is open changes nothing.
        if !again && self.0.current.borrow().as_ref() == Some(&target) && self.0.panel.widget().is_visible() {
            return;
        }
        self.0.current.replace(Some(target.clone()));
        self.mark_current();
        self.0.placement.show();
        if !again {
            self.0.panel.reading(&target);
        }
        if let Some(f) = self.0.open.borrow().as_ref() {
            f(&target);
        }
    }

    fn close(&self) {
        if self.0.current.take().is_some() {
            self.0.placement.hide();
            self.0.panel.forget();
            self.mark_current();
        }
    }

    fn open_menu(&self) {
        let inner = &self.0;
        let row = inner.shown.borrow().get(inner.selection.selected() as usize).cloned();
        let (Some(row), Some(widget)) = (row, menu::selected_row(&inner.list)) else { return };
        menu::show(&widget, self.sections(&row, &widget), None);
    }

    fn sections(&self, row: &Row, parent: &gtk::Widget) -> Sections {
        let weak = parent.downgrade();
        let copy = move |text: String| {
            let weak = weak.clone();
            move || {
                if let Some(parent) = weak.upgrade() {
                    menu::copy(&parent, &text);
                }
            }
        };
        match row {
            Row::Commit(commit) => {
                let (page, hash) = (self.clone(), commit.hash.clone());
                vec![vec![
                    Item::new(tr("Show in Graph"), move || page.show_in_graph(&hash)).into(),
                    Item::new(tr("Copy Hash"), copy(commit.hash.clone())).into(),
                ]]
            }
            Row::Line { line: Line::File { file, .. }, .. } => {
                vec![vec![Item::new(tr("Copy Path"), copy(file.path.clone())).into()]]
            }
            _ => vec![],
        }
    }
}

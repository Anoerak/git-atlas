//! The inspector right of the pull request and inbox tables: the title, the facts, each check and the files of the locked pull request.
//! The table's line shows at once and what GitHub says about it replaces it when the read is done. One list holds all of it, so that a
//! pull request with hundreds of files draws only the rows in view.

pub(crate) mod model;
mod row_view;
mod rows;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use atlas_core::status::FileChange;
use atlas_github::time::parse_timestamp_ms;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use model::Model;
use row_view::OnView;
pub use rows::Subject;
use rows::{Row, plan};

use crate::age::age_text;
use crate::cursor::Cursor;
use crate::details::files::{Line, folder_key};
use crate::i18n::tr;
use crate::lock::Marks;
use crate::poll::TICK_SECONDS;
use crate::settings::{self, FileView};
use crate::splice::splice_store;

/// How long the lock rests before the pull request is read, so that locking one row after another asks only for the one it stops on.
const SETTLE: Duration = Duration::from_millis(150);

/// Opens a file of a pull request: the repository, the number and the file.
pub type OpenFile = Rc<dyn Fn(&str, i64, &FileChange)>;

/// What the inspector asks of the window.
#[derive(Clone)]
pub struct Callbacks {
    /// Opens the pull request or thread on GitHub. The window knows which page is showing and whether the thread is marked read.
    pub open: Rc<dyn Fn()>,
    pub can_show: Rc<dyn Fn(&str) -> bool>,
    pub show_in_graph: Rc<dyn Fn(&str)>,
    /// A file of the pull request was chosen: the repository, the number and the file.
    pub open_file: OpenFile,
}

struct Inner {
    root: gtk::Box,
    pages: gtk::Stack,
    note: gtk::Label,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    shown: RefCell<Vec<Row>>,
    subject: RefCell<Option<Subject>>,
    // The read that waits for the selection to rest.
    pending: RefCell<Option<glib::SourceId>>,
    view: Cell<FileView>,
    folded: RefCell<HashSet<String>>,
    // The file whose patch is open in the panel, the lock: its row has the border.
    open_file: RefCell<Option<String>>,
    // The frames of the file rows in view, so the border moves without the rows being replaced and the keyboard losing its place.
    marks: Marks,
    // The highlighted file, by its path, kept across the rows being replaced.
    cursor: Rc<Cursor>,
    model: Model,
    link: Cell<u64>,
    open: gtk::Button,
    graph: gtk::Button,
    copy: gtk::Button,
    footer: gtk::Box,
    callbacks: Callbacks,
    zone: glib::TimeZone,
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.model.disconnect(self.link.get());
    }
}

#[derive(Clone)]
pub struct Inspector(Rc<Inner>);

fn now_ms() -> i64 {
    glib::real_time() / 1000
}

impl Inspector {
    pub fn new(callbacks: Callbacks) -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let factory = gtk::SignalListItemFactory::new();
        let list = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .single_click_activate(true)
            .css_classes(["changes-list", "detail-list"])
            .build();
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let note = gtk::Label::builder()
            .css_classes(["dim-label"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .margin_start(24)
            .margin_end(24)
            .build();
        let pages = gtk::Stack::new();
        pages.add_named(&scroller, Some("view"));
        pages.add_named(&note, Some("note"));
        pages.set_visible_child_name("note");
        let open = gtk::Button::builder()
            .label(crate::github::open_on())
            .css_classes(["suggested-action"])
            .hexpand(true)
            .build();
        let graph = gtk::Button::builder().label(tr("Show in Graph")).visible(false).build();
        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text(tr("Copy the link"))
            .sensitive(false)
            .build();
        let footer = gtk::Box::builder()
            .spacing(8)
            .margin_start(12)
            .margin_end(12)
            .margin_top(8)
            .margin_bottom(8)
            .visible(false)
            .build();
        for button in [&open, &graph, &copy] {
            footer.append(button);
        }
        let root = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["pull-inspector"]).build();
        root.append(&pages);
        let line = gtk::Separator::new(gtk::Orientation::Horizontal);
        footer.bind_property("visible", &line, "visible").sync_create().build();
        root.append(&line);
        root.append(&footer);
        let model = model::shared();
        let inspector = Inspector(Rc::new(Inner {
            root,
            pages,
            note,
            store,
            selection,
            list,
            shown: RefCell::default(),
            subject: RefCell::default(),
            pending: RefCell::default(),
            view: Cell::new(settings::shared().file_view()),
            folded: RefCell::default(),
            open_file: RefCell::default(),
            marks: Marks::default(),
            cursor: Cursor::new(),
            model: model.clone(),
            link: Cell::new(0),
            open,
            graph,
            copy,
            footer,
            callbacks,
            zone: glib::TimeZone::local(),
        }));
        inspector.wire(&factory);
        inspector
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.root.upcast_ref()
    }

    /// Puts the keyboard on the rows of the details.
    pub fn focus(&self) -> bool {
        // Only the files of a pull request can be highlighted: a thread's details take the keyboard as they are.
        let opens = self.0.subject.borrow().as_ref().is_some_and(|subject| subject.pull && subject.number.is_some());
        crate::panels::focus_first_row(&self.0.list, &self.0.selection, move |object| {
            opens
                && object
                    .downcast_ref::<glib::BoxedAnyObject>()
                    .is_some_and(|boxed| matches!(*boxed.borrow::<Row>(), Row::File(Line::File { .. })))
        })
    }

    fn wire(&self, factory: &gtk::SignalListItemFactory) {
        let weak = Rc::downgrade(&self.0);
        let on_view: OnView = Rc::new({
            let weak = weak.clone();
            move |choice| {
                if let Some(inner) = weak.upgrade() {
                    Inspector(inner).set_view(choice);
                }
            }
        });
        factory.connect_bind({
            let weak = weak.clone();
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
                let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
                let row = object.borrow::<Row>();
                // A folder folds when pressed. A file opens its patch, which only a pull request has.
                let opens = weak.upgrade().is_some_and(|inner| {
                    inner.subject.borrow().as_ref().is_some_and(|subject| subject.pull && subject.number.is_some())
                });
                let file = opens && matches!(*row, Row::File(Line::File { .. }));
                item.set_activatable(matches!(*row, Row::File(Line::Dir { .. })) || file);
                item.set_selectable(file);
                let mut child = row_view::build(&row, &on_view);
                if let (Row::File(Line::File { file, .. }), Some(inner)) = (&*row, weak.upgrade()) {
                    child = inner.marks.frame(&child, &file.path, inner.open_file.borrow().as_deref()).upcast();
                }
                item.set_child(Some(&child));
            }
        });
        // The arrow keys and the pointer only highlight a file; a press, or Return, opens its patch, and that locks it.
        self.0.cursor.watch(&self.0.selection, {
            let weak = weak.clone();
            move |position| match weak.upgrade()?.shown.borrow().get(position as usize) {
                Some(Row::File(Line::File { file, .. })) => Some(file.path.clone()),
                _ => None,
            }
        });
        self.0.list.connect_activate({
            let inspector = self.clone();
            move |_, position| inspector.activate(position)
        });
        let link = self.0.model.connect({
            let weak = weak.clone();
            move || {
                if let Some(inner) = weak.upgrade() {
                    Inspector(inner).rebuild();
                }
            }
        });
        self.0.link.set(link);
        self.0.open.connect_clicked({
            let open = self.0.callbacks.open.clone();
            move |_| open()
        });
        self.0.graph.connect_clicked({
            let inspector = self.clone();
            move |_| {
                if let Some(subject) = inspector.0.subject.borrow().as_ref() {
                    (inspector.0.callbacks.show_in_graph)(&subject.repo);
                }
            }
        });
        self.0.copy.connect_clicked({
            let inspector = self.clone();
            move |_| {
                if let Some(url) = inspector.url()
                    && let Some(display) = gdk::Display::default()
                {
                    display.clipboard().set_text(&url);
                }
            }
        });
        // The checks of the open pull request change while it is open, so it is read again on the inbox interval.
        glib::timeout_add_seconds_local(TICK_SECONDS, move || {
            let Some(inner) = weak.upgrade() else { return glib::ControlFlow::Break };
            if let Some(subject) = inner.subject.borrow().as_ref()
                && subject.pull
                && let Some(number) = subject.number
            {
                inner.model.refresh_if_due(&subject.repo, number, settings::shared().inbox_refresh());
            }
            glib::ControlFlow::Continue
        });
    }

    /// Shows `subject`, in place of the one before it. The folders closed in the last pull request stay closed.
    pub fn show(&self, subject: Subject) {
        let read = subject.number.filter(|_| subject.pull).map(|number| (subject.repo.clone(), number));
        let before = self
            .0
            .subject
            .replace(Some(subject))
            .and_then(|old| old.number.filter(|_| old.pull).map(|number| (old.repo, number)));
        if before.as_ref() != read.as_ref() {
            self.set_open_file(None);
            self.0.cursor.set(None);
        }
        self.0.pages.set_visible_child_name("view");
        self.cancel_wait();
        if let Some((repo, number)) = read {
            if before.as_ref() == Some(&(repo.clone(), number)) {
                // The same one again, as the page redraws: the model reads it only if it is old.
                self.0.model.load(&repo, number, false);
            } else {
                let weak = Rc::downgrade(&self.0);
                let id = glib::timeout_add_local_once(SETTLE, move || {
                    if let Some(inner) = weak.upgrade() {
                        inner.pending.take();
                        inner.model.load(&repo, number, false);
                    }
                });
                self.0.pending.replace(Some(id));
            }
        }
        self.rebuild();
    }

    fn cancel_wait(&self) {
        if let Some(id) = self.0.pending.take() {
            id.remove();
        }
    }

    /// Nothing is locked: the column says what to do and drops what it had.
    pub fn clear(&self, hint: &str) {
        self.cancel_wait();
        self.0.subject.take();
        self.0.cursor.set(None);
        self.0.note.set_label(hint);
        self.0.pages.set_visible_child_name("note");
        self.0.shown.borrow_mut().clear();
        self.0.store.remove_all();
        self.buttons();
    }

    fn url(&self) -> Option<String> {
        let subject = self.0.subject.borrow();
        let subject = subject.as_ref()?;
        let detail =
            subject.number.filter(|_| subject.pull).and_then(|number| self.0.model.known(&subject.repo, number).value);
        detail
            .map(|detail| detail.url.clone())
            .or_else(|| subject.fallback.as_ref().map(|pr| pr.url.clone()))
            .or_else(|| subject.url.clone())
    }

    fn buttons(&self) {
        let shown = self.0.subject.borrow().as_ref().map(|subject| subject.repo.clone());
        self.0.footer.set_visible(shown.is_some());
        self.0.open.set_sensitive(shown.is_some());
        self.0.copy.set_sensitive(self.url().is_some());
        self.0.graph.set_visible(shown.as_deref().is_some_and(|repo| (self.0.callbacks.can_show)(repo)));
    }

    fn set_view(&self, view: FileView) {
        if self.0.view.replace(view) != view {
            self.rebuild();
        }
    }

    fn rebuild(&self) {
        let inner = &self.0;
        let rows = {
            let subject = inner.subject.borrow();
            let Some(subject) = subject.as_ref() else { return };
            let known = subject
                .number
                .filter(|_| subject.pull)
                .map(|number| inner.model.known(&subject.repo, number))
                .unwrap_or_default();
            let now = now_ms();
            let ago = |at: &str| {
                parse_timestamp_ms(at).map(|ms| age_text(ms / 1000, now / 1000, &inner.zone, true)).unwrap_or_default()
            };
            plan(subject, &known, now, inner.view.get(), &inner.folded.borrow(), &ago)
        };
        // GTK adjusts the selection when the rows change and again when it lays them out: until then no selection counts as the
        // person's, and the highlight is put back on its file.
        inner.cursor.hush();
        splice_store(&inner.store, &mut inner.shown.borrow_mut(), rows);
        self.restore_cursor();
        let inspector = self.clone();
        glib::idle_add_local_once(move || {
            inspector.restore_cursor();
            inspector.0.cursor.unhush();
        });
        self.buttons();
    }

    fn restore_cursor(&self) {
        let shown = self.0.shown.borrow();
        let found = |path: &str| {
            shown.iter().position(|row| matches!(row, Row::File(Line::File { file, .. }) if file.path == path))
        };
        self.0.cursor.restore(&self.0.selection, found);
    }

    /// The file whose patch is open in the panel, or None: its row has the border of the locked one.
    pub fn set_open_file(&self, path: Option<String>) {
        let before = self.0.open_file.replace(path.clone());
        if before != path {
            self.0.marks.lock(path.as_deref());
        }
    }

    fn activate(&self, position: u32) {
        let row = self.0.shown.borrow().get(position as usize).cloned();
        if let Some(Row::File(Line::File { file, .. })) = &row {
            let pull = self.0.subject.borrow().as_ref().and_then(|subject| {
                subject.number.filter(|_| subject.pull).map(|number| (subject.repo.clone(), number))
            });
            if let Some((repo, number)) = pull {
                (self.0.callbacks.open_file)(&repo, number, file);
            }
        }
        if let Some(Row::File(Line::Dir { path, .. })) = row {
            let key = folder_key(&path);
            let mut folded = self.0.folded.borrow_mut();
            if !folded.remove(&key) {
                folded.insert(key);
            }
            drop(folded);
            self.rebuild();
        }
    }
}

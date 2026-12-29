//! The column right of the graph: the selected commit's message, its parents and its files. One list holds all of it, so that a
//! commit with thousands of files draws only the rows in view.

pub(crate) mod files;
mod message;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use atlas_core::commit_detail::CommitView;
use atlas_core::diff_model::DiffTarget;
use files::{Line, folder_key, lines};
use gtk::prelude::*;
use gtk::{gio, glib};
use message::Message;

use crate::changes::row::{dir_row, plain_file_row};
use crate::cursor::Cursor;
use crate::i18n::{n_, tr, tr_f, tr_nf};
use crate::lock::Marks;
use crate::settings::{self, FileView};
use crate::splice::splice_store;

const HINT: &str = n_("Select a commit to see its message and files.");

#[derive(Clone, PartialEq, Eq)]
enum Row {
    Message(Box<Message>),
    Heading { count: usize, view: FileView },
    Line(Line),
}

type Open = Rc<RefCell<Option<Box<dyn Fn(DiffTarget)>>>>;

#[derive(Clone)]
pub struct CommitDetails(Rc<Inner>);

struct Inner {
    widget: gtk::Stack,
    note: gtk::Label,
    store: gio::ListStore,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    shown: RefCell<Vec<Row>>,
    commit: RefCell<Option<CommitView>>,
    view: Cell<FileView>,
    folded: RefCell<HashSet<String>>,
    // The commit and the file whose diff is open: the lock. It is marked in the list while that commit is the one shown.
    open_file: RefCell<Option<(String, String)>>,
    // The highlighted file by its path, and the path of the locked one with the frames of the rows that show a file.
    cursor: Rc<Cursor>,
    marks: Marks,
    locked: Rc<RefCell<Option<String>>>,
    open: Open,
}

fn heading(count: usize, view: FileView, on_view: impl Fn(FileView) + 'static) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).margin_start(14).margin_end(12).margin_top(6).margin_bottom(2).build();
    let title = tr_nf!("{count} file changed", "{count} files changed", count);
    row.append(
        &gtk::Label::builder().label(title).xalign(0.0).hexpand(true).css_classes(["commit-files-title"]).build(),
    );
    let tree = gtk::ToggleButton::builder().label(tr("Tree")).active(view == FileView::Tree).build();
    let flat = gtk::ToggleButton::builder().label(tr("List")).group(&tree).active(view == FileView::List).build();
    let modes = gtk::Box::builder().css_classes(["linked"]).valign(gtk::Align::Center).build();
    modes.append(&tree);
    modes.append(&flat);
    let on_view = Rc::new(on_view);
    for (button, choice) in [(&tree, FileView::Tree), (&flat, FileView::List)] {
        let on_view = on_view.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                on_view(choice);
            }
        });
    }
    row.append(&modes);
    row
}

impl CommitDetails {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::builder().model(&store).autoselect(false).can_unselect(true).build();
        let factory = gtk::SignalListItemFactory::new();
        let list = gtk::ListView::builder().model(&selection).factory(&factory).single_click_activate(true).build();
        list.add_css_class("changes-list");
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let note = gtk::Label::builder()
            .css_classes(["dim-label"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .margin_start(24)
            .margin_end(24)
            .label(tr(HINT))
            .build();
        let widget = gtk::Stack::new();
        widget.add_css_class("commit-details");
        widget.add_named(&scroller, Some("view"));
        widget.add_named(&note, Some("note"));
        widget.set_visible_child_name("note");
        let details = CommitDetails(Rc::new(Inner {
            widget,
            note,
            store,
            selection,
            list,
            shown: RefCell::default(),
            commit: RefCell::default(),
            view: Cell::new(settings::shared().file_view()),
            folded: RefCell::default(),
            open_file: RefCell::default(),
            cursor: Cursor::new(),
            marks: Marks::default(),
            locked: Rc::default(),
            open: Rc::default(),
        }));
        details.wire(&factory);
        details
    }

    fn wire(&self, factory: &gtk::SignalListItemFactory) {
        let weak = Rc::downgrade(&self.0);
        let (marks, locked) = (self.0.marks.clone(), self.0.locked.clone());
        self.0.cursor.watch(&self.0.selection, {
            let weak = weak.clone();
            move |position| match weak.upgrade()?.shown.borrow().get(position as usize) {
                Some(Row::Line(Line::File { file, .. })) => Some(file.path.clone()),
                _ => None,
            }
        });
        factory.connect_bind(move |_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
            let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
            let row = object.borrow::<Row>();
            // Only a file is selected; a folder folds when pressed, and the message and the heading do nothing.
            item.set_selectable(matches!(*row, Row::Line(Line::File { .. })));
            item.set_activatable(matches!(*row, Row::Line(_)));
            let child: gtk::Widget = match &*row {
                Row::Message(message) => message::build(message).upcast(),
                Row::Heading { count, view } => {
                    let weak = weak.clone();
                    heading(*count, *view, move |choice| {
                        if let Some(inner) = weak.upgrade() {
                            CommitDetails(inner).set_view(choice);
                        }
                    })
                    .upcast()
                }
                Row::Line(Line::Dir { name, depth, folded, additions, deletions, .. }) => {
                    dir_row(name, *depth, *folded, *additions, *deletions).upcast()
                }
                Row::Line(Line::File { file, depth, tree }) => {
                    marks.frame(&plain_file_row(file, *depth, *tree), &file.path, locked.borrow().as_deref()).upcast()
                }
            };
            item.set_child(Some(&child));
        });
        self.0.list.connect_activate({
            let details = self.clone();
            move |_, position| details.activate(position)
        });
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Puts the keyboard on the files of the commit.
    pub fn focus(&self) -> bool {
        crate::panels::focus_first_row(&self.0.list, &self.0.selection, |object| {
            object
                .downcast_ref::<glib::BoxedAnyObject>()
                .is_some_and(|boxed| matches!(*boxed.borrow::<Row>(), Row::Line(Line::File { .. })))
        })
    }

    /// Called with the file of the shown commit that was pressed, as the target its diff is read for.
    pub fn connect_open(&self, f: impl Fn(DiffTarget) + 'static) {
        *self.0.open.borrow_mut() = Some(Box::new(f));
    }

    /// The hash of the commit shown, if one is.
    pub fn shown(&self) -> Option<String> {
        self.0.commit.borrow().as_ref().map(|view| view.detail.hash.clone())
    }

    /// Shows the commit, in place of the one before it. The folders closed in the last commit stay closed.
    pub fn show(&self, view: CommitView) {
        // The highlight belongs to the rows of the commit it was on.
        if self.shown().as_deref() != Some(view.detail.hash.as_str()) {
            self.0.cursor.set(None);
        }
        self.0.commit.replace(Some(view));
        self.0.widget.set_visible_child_name("view");
        self.rebuild();
    }

    /// Nothing is selected, or the selection is not a commit: the column says so and drops the commit it had.
    pub fn clear(&self) {
        self.say(&tr(HINT));
    }

    /// The commit could not be read. The column says why instead of keeping the one before it.
    pub fn fail(&self, reason: &str) {
        self.say(&tr_f!("The commit could not be read.\n{reason}", reason = reason));
    }

    fn say(&self, text: &str) {
        self.0.commit.take();
        self.0.cursor.set(None);
        self.0.note.set_label(text);
        self.0.widget.set_visible_child_name("note");
        self.0.shown.borrow_mut().clear();
        self.0.store.remove_all();
    }

    /// The commit and file whose diff is open, or None.
    pub fn mark_open(&self, file: Option<(&str, &str)>) {
        self.0.open_file.replace(file.map(|(hash, path)| (hash.to_string(), path.to_string())));
        self.lock_open();
    }

    fn set_view(&self, view: FileView) {
        if self.0.view.replace(view) != view {
            self.rebuild();
        }
    }

    fn rebuild(&self) {
        let inner = &self.0;
        let rows = {
            let commit = inner.commit.borrow();
            let Some(commit) = commit.as_ref() else { return };
            let mut rows = vec![Row::Message(Box::new(Message {
                detail: commit.detail.clone(),
                avatar: commit.author_avatar.clone(),
            }))];
            if !commit.files.is_empty() {
                rows.push(Row::Heading { count: commit.files.len(), view: inner.view.get() });
                rows.extend(lines(&commit.files, inner.view.get(), &inner.folded.borrow()).into_iter().map(Row::Line));
            }
            rows
        };
        // GTK adjusts the selection when the rows change and again when it lays them out: until then no selection counts as the
        // person's, and the highlight is put back on its file.
        inner.cursor.hush();
        splice_store(&inner.store, &mut inner.shown.borrow_mut(), rows);
        self.restore_cursor();
        self.lock_open();
        let details = self.clone();
        glib::idle_add_local_once(move || {
            details.restore_cursor();
            details.0.cursor.unhush();
        });
    }

    fn restore_cursor(&self) {
        let shown = self.0.shown.borrow();
        let found = |path: &str| {
            shown.iter().position(|row| matches!(row, Row::Line(Line::File { file, .. }) if file.path == path))
        };
        self.0.cursor.restore(&self.0.selection, found);
    }

    // The border goes on the row of the open file, while the commit it belongs to is the one shown.
    fn lock_open(&self) {
        let inner = &self.0;
        let shown = self.shown();
        let open = inner.open_file.borrow();
        let path =
            open.as_ref().filter(|(hash, _)| shown.as_deref() == Some(hash.as_str())).map(|(_, path)| path.clone());
        inner.locked.replace(path.clone());
        inner.marks.lock(path.as_deref());
    }

    fn activate(&self, position: u32) {
        let row = self.0.shown.borrow().get(position as usize).cloned();
        match row {
            Some(Row::Line(Line::Dir { path, .. })) => {
                let key = folder_key(&path);
                let mut folded = self.0.folded.borrow_mut();
                if !folded.remove(&key) {
                    folded.insert(key);
                }
                drop(folded);
                self.rebuild();
            }
            Some(Row::Line(Line::File { file, .. })) => {
                let Some(view) = self.0.commit.borrow().clone() else { return };
                let target = DiffTarget::Commit {
                    hash: view.detail.hash.clone(),
                    parent: view.detail.parents.first().cloned(),
                    file,
                };
                if let Some(f) = self.0.open.borrow().as_ref() {
                    f(target);
                }
            }
            _ => {}
        }
    }
}

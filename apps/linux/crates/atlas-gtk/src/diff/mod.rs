//! The diff panel under the Changes list: a header and the lines of one file, inline or side by side.

mod entries;
mod header;
mod row;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::diff_model::{DiffTarget, FileDiff};
use entries::{Entry, entries, message};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use header::Header;

use crate::i18n::{tr, tr_f};
use crate::splice::splice_store;

type Callback = Rc<RefCell<Option<Box<dyn Fn()>>>>;

#[derive(Clone)]
pub struct DiffPanel(Rc<Inner>);

struct Inner {
    widget: gtk::Box,
    header: Header,
    store: gio::ListStore,
    body: gtk::Stack,
    message: gtk::Label,
    shown: RefCell<Vec<Entry>>,
    // The file the panel was last given, to know whether a new read is the same file again.
    target: RefCell<Option<DiffTarget>>,
    diff: RefCell<Option<FileDiff>>,
    on_close: Callback,
}

fn layout_of(choice: crate::settings::DiffLayout) -> entries::Layout {
    match choice {
        crate::settings::DiffLayout::Inline => entries::Layout::Inline,
        crate::settings::DiffLayout::Split => entries::Layout::Split,
    }
}

impl DiffPanel {
    pub fn new() -> Self {
        let header = Header::new();
        header.set_layout(layout_of(crate::settings::shared().diff_layout()));
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_bind(|_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
            let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else { return };
            item.set_selectable(false);
            item.set_activatable(false);
            item.set_child(Some(&row::build(&object.borrow::<Entry>())));
        });
        let list =
            gtk::ListView::builder().model(&gtk::NoSelection::new(Some(store.clone()))).factory(&factory).build();
        list.add_css_class("diff-list");
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        let message = gtk::Label::builder()
            .css_classes(["dim-label"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .margin_start(24)
            .margin_end(24)
            .build();
        let body = gtk::Stack::builder().vexpand(true).build();
        body.add_named(&scroller, Some("list"));
        body.add_named(&message, Some("message"));

        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        widget.add_css_class("diff-panel");
        widget.append(&header.widget);
        widget.append(&body);
        let panel = DiffPanel(Rc::new(Inner {
            widget,
            header,
            store,
            body,
            message,
            shown: RefCell::default(),
            target: RefCell::default(),
            diff: RefCell::default(),
            on_close: Rc::default(),
        }));
        panel.wire();
        panel
    }

    fn wire(&self) {
        let inner = &self.0;
        // A new default in Settings is applied to the panel at once; the header's own buttons change only this panel.
        let weak = Rc::downgrade(&self.0);
        let id = Cell::new(Some(crate::settings::shared().connect_diff_layout_notify(move |settings| {
            if let Some(inner) = weak.upgrade() {
                inner.header.set_layout(layout_of(settings.diff_layout()));
            }
        })));
        inner.widget.connect_destroy(move |_| {
            if let Some(id) = id.take() {
                crate::settings::shared().disconnect(id);
            }
        });
        inner.header.split.connect_toggled({
            let panel = self.clone();
            move |_| panel.rebuild()
        });
        inner.header.close.connect_clicked({
            let panel = self.clone();
            move |_| panel.close()
        });
        inner.header.copy.connect_clicked({
            let panel = self.clone();
            move |_| {
                if let (Some(target), Some(display)) = (panel.0.target.borrow().as_ref(), gdk::Display::default()) {
                    display.clipboard().set_text(&target.file().path);
                }
            }
        });
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Adds a button that goes back to what the panel was opened from, and calls `f` when it is pressed.
    pub fn connect_back(&self, f: impl Fn() + 'static) {
        self.0.header.back.set_visible(true);
        self.0.header.back.connect_clicked(move |_| f());
    }

    /// Called when the close button is pressed. The page that holds the panel hides it and forgets the file.
    pub fn connect_close(&self, f: impl Fn() + 'static) {
        *self.0.on_close.borrow_mut() = Some(Box::new(f));
    }

    fn close(&self) {
        if let Some(f) = self.0.on_close.borrow().as_ref() {
            f();
        }
    }

    /// The file is being read. What the panel shows stays while it is the same file, so that a refresh does not blank it.
    pub fn reading(&self, target: &DiffTarget) {
        let same = self.0.target.borrow().as_ref().is_some_and(|shown| shown.same_file(target));
        self.0.header.set(target, None);
        self.0.target.replace(Some(target.clone()));
        if !same {
            self.0.diff.take();
            self.say(&tr("Reading"));
        }
    }

    pub fn show(&self, target: &DiffTarget, result: Result<FileDiff, String>) {
        // The same file read again, as it is already shown: nothing to redraw.
        if let Ok(diff) = &result
            && self.0.diff.borrow().as_ref() == Some(diff)
            && self.0.target.borrow().as_ref() == Some(target)
        {
            return;
        }
        self.0.target.replace(Some(target.clone()));
        match result {
            Ok(diff) => {
                self.0.header.set(target, Some(&diff));
                self.0.diff.replace(Some(diff));
                self.rebuild();
            }
            Err(error) => {
                self.0.header.set(target, None);
                self.0.diff.take();
                self.say(&tr_f!("This file's changes could not be read.\n{error}", error = error));
            }
        }
    }

    pub fn forget(&self) {
        self.0.target.take();
        self.0.diff.take();
        splice_store(&self.0.store, &mut self.0.shown.borrow_mut(), Vec::new());
    }

    fn say(&self, text: &str) {
        splice_store(&self.0.store, &mut self.0.shown.borrow_mut(), Vec::new());
        self.0.message.set_label(text);
        self.0.body.set_visible_child_name("message");
    }

    fn rebuild(&self) {
        let diff = self.0.diff.borrow();
        let Some(diff) = diff.as_ref() else { return };
        if let Some(text) = message(diff) {
            return self.say(&text);
        }
        splice_store(&self.0.store, &mut self.0.shown.borrow_mut(), entries(diff, self.0.header.layout()));
        self.0.body.set_visible_child_name("list");
    }
}

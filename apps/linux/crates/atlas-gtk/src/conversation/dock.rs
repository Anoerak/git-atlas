//! Where the conversation sits: under the table of the pull request window, at the height it was dragged to, opened by the button in the
//! header and by choosing a pull request, closed by its own button or Escape.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;

use super::Conversation;
use crate::changes::placement::{LIST_MIN, PANEL_MIN, Placement};

// A page of a pull request is long, so the panel starts taller than the diff panel does. macOS starts at 520, which does not fit the
// 680 px window this one opens at and still leaves a table to look at.
const PANEL_HEIGHT: i32 = 400;

struct Inner {
    paned: gtk::Paned,
    view: Conversation,
    placement: Placement,
    toggle: gtk::ToggleButton,
    // Puts the keyboard back on the list above the panel.
    refocus: Box<dyn Fn()>,
    // The pull request that is selected, and whether the panel is wanted open.
    subject: RefCell<Option<(String, i64)>>,
    wanted: Cell<bool>,
}

#[derive(Clone)]
pub struct Dock(Rc<Inner>);

impl Dock {
    /// `top` is what sits above the panel; `toggle` is the header button that shows and hides it; `refocus` puts the keyboard on the list.
    pub fn new(top: &gtk::Widget, toggle: &gtk::ToggleButton, refocus: impl Fn() + 'static) -> Self {
        let view = Conversation::new();
        top.set_size_request(-1, LIST_MIN);
        view.widget().set_size_request(-1, PANEL_MIN);
        view.widget().set_visible(false);
        let paned = gtk::Paned::builder()
            .orientation(gtk::Orientation::Vertical)
            .start_child(top)
            .end_child(view.widget())
            .resize_start_child(true)
            .resize_end_child(false)
            .shrink_start_child(false)
            .shrink_end_child(false)
            .wide_handle(true)
            .build();
        let placement = Placement::with_height(&paned, top, view.widget(), PANEL_HEIGHT);
        toggle.set_sensitive(false);
        let dock = Dock(Rc::new(Inner {
            paned,
            view,
            placement,
            toggle: toggle.clone(),
            refocus: Box::new(refocus),
            subject: RefCell::default(),
            wanted: Cell::new(true),
        }));
        let weak = Rc::downgrade(&dock.0);
        toggle.connect_toggled(move |button| {
            if let Some(inner) = weak.upgrade() {
                Dock(inner).set_wanted(button.is_active());
            }
        });
        dock.0.view.connect_close({
            let weak = Rc::downgrade(&dock.0);
            move || {
                if let Some(inner) = weak.upgrade() {
                    inner.toggle.set_active(false);
                }
            }
        });
        dock
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.paned.upcast_ref()
    }

    /// The conversation itself, under the list.
    pub fn panel(&self) -> &gtk::Widget {
        self.0.view.widget()
    }

    fn set_wanted(&self, wanted: bool) {
        self.0.wanted.set(wanted);
        self.sync();
    }

    fn sync(&self) {
        let inner = &self.0;
        if inner.wanted.get() && inner.subject.borrow().is_some() {
            inner.placement.show();
        } else {
            self.keep_focus();
            inner.placement.hide();
        }
    }

    /// A file of a pull request was chosen in the inspector: the panel opens, if it was closed, and shows its patch.
    pub fn open_file(&self, repo: &str, number: i64, file: &atlas_core::status::FileChange) {
        let inner = &self.0;
        if inner.subject.borrow().as_ref().map(|(known, at)| (known.as_str(), *at)) != Some((repo, number)) {
            self.select(Some((repo, number)));
        }
        inner.wanted.set(true);
        inner.toggle.set_active(true);
        self.sync();
        inner.view.open_file(repo, number, file);
    }

    /// Called with the path of the file that is open in the panel, or None when none is.
    pub fn connect_file(&self, f: impl Fn(Option<String>) + 'static) {
        self.0.view.connect_file(f);
    }

    /// A hidden panel cannot hold the keyboard: it goes back to the list above, instead of to wherever GTK would put it.
    fn keep_focus(&self) {
        let panel = self.0.view.widget();
        let inside = panel.root().and_then(|root| root.focus()).is_some_and(|focus| focus.is_ancestor(panel));
        if inside {
            (self.0.refocus)();
        }
    }

    /// The selection moved to this pull request, or to nothing. A new pull request opens the panel again, as it does on macOS.
    pub fn select(&self, subject: Option<(&str, i64)>) {
        let inner = &self.0;
        let changed = inner.subject.borrow().as_ref().map(|(repo, number)| (repo.as_str(), *number)) != subject;
        inner.subject.replace(subject.map(|(repo, number)| (repo.to_string(), number)));
        inner.toggle.set_sensitive(subject.is_some());
        match subject {
            Some((repo, number)) => {
                if changed {
                    inner.wanted.set(true);
                    inner.toggle.set_active(true);
                }
                inner.view.show(repo, number);
            }
            None => inner.view.clear(),
        }
        self.sync();
    }
}

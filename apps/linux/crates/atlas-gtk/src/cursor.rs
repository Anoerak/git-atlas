//! The highlight of a list kept by the key of its row while rows are replaced under it. GTK drops or moves the selection of a list when
//! the row it was on is replaced, and adjusts it once more when the rows are laid out; neither is a choice of the person.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;

#[derive(Default)]
pub struct Cursor {
    key: RefCell<Option<String>>,
    hushed: Cell<u32>,
}

impl Cursor {
    pub fn new() -> Rc<Self> {
        Rc::default()
    }

    /// Notes the key of the row the person highlights. `key_at` gives the key of the row at a position, none for a row that has none.
    pub fn watch(self: &Rc<Self>, selection: &gtk::SingleSelection, key_at: impl Fn(u32) -> Option<String> + 'static) {
        let cursor = self.clone();
        selection.connect_selected_notify(move |selection| {
            if cursor.hushed.get() == 0 {
                cursor.key.replace(key_at(selection.selected()));
            }
        });
    }

    pub fn key(&self) -> Option<String> {
        self.key.borrow().clone()
    }

    pub fn set(&self, key: Option<String>) {
        self.key.replace(key);
    }

    /// Until `unhush`, no change of the selection counts as the person's.
    pub fn hush(&self) {
        self.hushed.set(self.hushed.get() + 1);
    }

    pub fn unhush(&self) {
        self.hushed.set(self.hushed.get() - 1);
    }

    /// Puts the selection on the noted row, where `position_of` finds it, or on none when the row is gone.
    pub fn restore(&self, selection: &gtk::SingleSelection, position_of: impl Fn(&str) -> Option<usize>) {
        self.hush();
        match self.key().as_deref().and_then(position_of) {
            Some(at) => selection.set_selected(at as u32),
            None => {
                selection.unselect_all();
            }
        }
        self.unhush();
    }
}

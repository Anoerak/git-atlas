use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::ObjectExt;

type Entry = (PathBuf, glib::WeakRef<adw::ApplicationWindow>);

/// Which window shows which repository. Entries of closed windows drop out on their own.
#[derive(Clone, Default)]
pub struct Registry(Rc<RefCell<Vec<Entry>>>);

impl Registry {
    pub fn find(&self, root: &Path) -> Option<adw::ApplicationWindow> {
        self.0.borrow().iter().find(|(path, _)| path == root).and_then(|(_, window)| window.upgrade())
    }

    /// The repositories that have a window.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.0.borrow().iter().filter(|(_, window)| window.upgrade().is_some()).map(|(path, _)| path.clone()).collect()
    }

    pub fn holds(&self, window: &adw::ApplicationWindow) -> bool {
        self.0.borrow().iter().any(|(_, held)| held.upgrade().as_ref() == Some(window))
    }

    pub fn clear(&self, window: &adw::ApplicationWindow) {
        self.0.borrow_mut().retain(|(_, held)| held.upgrade().is_some_and(|held| &held != window));
    }

    /// A window shows one repository: this replaces what it was registered for.
    pub fn set(&self, window: &adw::ApplicationWindow, root: PathBuf) {
        self.clear(window);
        self.0.borrow_mut().push((root, window.downgrade()));
    }
}

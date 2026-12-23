//! The lock on a row of a list: the row whose details are shown beside the list. The pointer and the arrow keys only highlight rows;
//! a press, or Return, locks one, and the locked row keeps a border while the highlight moves on.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;

/// Gives `view`, the line a factory built, the border of the locked row, or takes it away. The class goes on the view and not on the
/// row the list makes around it: GTK reports criticals when a class is added to that row while a line is being bound. The view fills
/// the row for the border to reach its edges.
pub fn mark(view: &impl IsA<gtk::Widget>, locked: bool) {
    if locked {
        view.add_css_class("locked");
    } else {
        view.remove_css_class("locked");
    }
}

/// The frames of the lines a file list has bound, each with the key of its row, so that the lock moves without the rows being replaced:
/// replacing the row that has the keyboard sends the next arrow key to the top of the list.
#[derive(Clone, Default)]
pub struct Marks(Rc<RefCell<Vec<Framed>>>);

type Framed = (glib::WeakRef<gtk::Widget>, String);

impl Marks {
    /// A frame around `line` that fills its row, so that the border reaches the edges: the lines of a file list are indented with
    /// margins. It is marked at once when `key` is the locked one.
    pub fn frame(&self, line: &impl IsA<gtk::Widget>, key: &str, locked: Option<&str>) -> gtk::Box {
        let frame = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        line.set_hexpand(true);
        frame.append(line);
        mark(&frame, Some(key) == locked);
        let mut frames = self.0.borrow_mut();
        frames.retain(|(weak, _)| weak.upgrade().is_some());
        frames.push((frame.upcast_ref::<gtk::Widget>().downgrade(), key.to_string()));
        frame
    }

    /// Moves the lock to the row with this key, or to none.
    pub fn lock(&self, key: Option<&str>) {
        for (weak, name) in self.0.borrow().iter() {
            if let Some(frame) = weak.upgrade() {
                mark(&frame, Some(name.as_str()) == key);
            }
        }
    }
}

/// The views a list has made, so that the lock can move to one that is not bound again.
pub struct Views<V: IsA<gtk::Widget>>(Rc<RefCell<Vec<glib::WeakRef<V>>>>);

impl<V: IsA<gtk::Widget>> Clone for Views<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V: IsA<gtk::Widget>> Default for Views<V> {
    fn default() -> Self {
        Self(Rc::default())
    }
}

impl<V: IsA<gtk::Widget>> Views<V> {
    pub fn add(&self, view: &V) {
        self.0.borrow_mut().push(view.downgrade());
    }

    /// Calls `f` with each view that is still alive.
    pub fn each(&self, f: impl Fn(&V)) {
        self.0.borrow_mut().retain(|weak| match weak.upgrade() {
            Some(view) => {
                f(&view);
                true
            }
            None => false,
        });
    }
}

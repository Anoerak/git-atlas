//! The keys that go to a part of the window. A press shows the panel and gives it the keyboard; a press while the keyboard is
//! in it hides the panel and puts the keyboard back on the list. A panel that exists only while something is open in it (a diff)
//! cannot be shown by a key, only entered and closed.

use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;

#[derive(Clone)]
pub struct Panel {
    root: gtk::Widget,
    shown: Rc<dyn Fn() -> bool>,
    show: Rc<dyn Fn(bool)>,
    enter: Rc<dyn Fn() -> bool>,
}

impl Panel {
    /// `enter` puts the keyboard on the part of the panel that holds its rows; it answers false when there is nothing to put it on yet.
    pub fn new(
        root: &impl IsA<gtk::Widget>,
        shown: impl Fn() -> bool + 'static,
        show: impl Fn(bool) + 'static,
        enter: impl Fn() -> bool + 'static,
    ) -> Self {
        Self { root: root.clone().upcast(), shown: Rc::new(shown), show: Rc::new(show), enter: Rc::new(enter) }
    }

    /// A panel whose keyboard target is the first list or text in it.
    pub fn with_body(
        root: &impl IsA<gtk::Widget>,
        shown: impl Fn() -> bool + 'static,
        show: impl Fn(bool) + 'static,
    ) -> Self {
        let body = root.clone().upcast::<gtk::Widget>();
        Self::new(root, shown, show, move || focus_body(&body))
    }

    pub fn press(&self, home: impl Fn()) {
        let shown = (self.shown)();
        if shown && holds_focus(&self.root) {
            (self.show)(false);
            home();
            return;
        }
        if !shown {
            (self.show)(true);
        }
        focus_soon(self.enter.clone());
    }
}

/// Whether the keyboard is in `root` or on it.
pub fn holds_focus(root: &gtk::Widget) -> bool {
    root.root().and_then(|root| root.focus()).is_some_and(|focus| &focus == root || focus.is_ancestor(root))
}

/// Puts the keyboard and the highlight on the first row of `list` that `can_highlight` accepts. A heading or a folder cannot take the
/// highlight and Down from it does nothing, so the list is entered past them; with no such row it is entered as it is.
pub fn focus_first_row(
    list: &gtk::ListView,
    selection: &gtk::SingleSelection,
    can_highlight: impl Fn(&glib::Object) -> bool,
) -> bool {
    let entered = list.grab_focus();
    for position in 0..selection.n_items() {
        if selection.item(position).is_some_and(|object| can_highlight(&object)) {
            list.scroll_to(position, gtk::ListScrollFlags::FOCUS | gtk::ListScrollFlags::SELECT, None);
            return true;
        }
    }
    entered
}

/// A panel that is sliding in cannot take the keyboard yet: it is tried on the next turn of the main loop, and once more a moment later.
pub fn focus_soon(enter: Rc<dyn Fn() -> bool>) {
    glib::idle_add_local_once(move || {
        if !enter() {
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                enter();
            });
        }
    });
}

/// Puts the keyboard on the first list or text in `root`, or else on its first scrolled area; a button of the header is not a target.
pub fn focus_body(root: &gtk::Widget) -> bool {
    let rows = |widget: &gtk::Widget| {
        widget.is::<gtk::ListView>()
            || widget.is::<gtk::ColumnView>()
            || widget.is::<gtk::TextView>()
            || widget.is::<gtk::ListBox>()
    };
    let scrolled = |widget: &gtk::Widget| widget.is::<gtk::ScrolledWindow>();
    find(root, &rows).or_else(|| find(root, &scrolled)).is_some_and(|target| target.grab_focus())
}

fn find(widget: &gtk::Widget, wanted: &dyn Fn(&gtk::Widget) -> bool) -> Option<gtk::Widget> {
    if !widget.is_mapped() {
        return None;
    }
    if wanted(widget) && widget.is_focusable() {
        return Some(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(next) = child {
        if let Some(found) = find(&next, wanted) {
            return Some(found);
        }
        child = next.next_sibling();
    }
    None
}

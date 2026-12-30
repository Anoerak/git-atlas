//! Where the diff panel sits under the Changes list: shown at a default height, then at the height the user dragged it to.

use std::cell::Cell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;

// The panel starts this tall, and may be dragged between PANEL_MIN and what leaves the part above it its own minimum: the list
// (LIST_MIN tall at least), the toolbar over it and the commit box under it.
const PANEL_HEIGHT: i32 = 320;
pub const PANEL_MIN: i32 = 160;
pub const LIST_MIN: i32 = 150;

#[derive(Clone)]
pub struct Placement(Rc<Inner>);

struct Inner {
    paned: gtk::Paned,
    // What sits above the panel.
    top: gtk::Widget,
    panel: gtk::Widget,
    // The height the user gave the panel. Only moves of the handle after the panel was put in place count as a choice.
    height: Cell<i32>,
    placed: Cell<bool>,
}

impl Placement {
    pub fn new(paned: &gtk::Paned, top: &gtk::Widget, panel: &gtk::Widget) -> Self {
        Self::with_height(paned, top, panel, PANEL_HEIGHT)
    }

    /// The same, for a panel that starts at another height than the diff panel does.
    pub fn with_height(paned: &gtk::Paned, top: &gtk::Widget, panel: &gtk::Widget, height: i32) -> Self {
        let placement = Placement(Rc::new(Inner {
            paned: paned.clone(),
            top: top.clone(),
            panel: panel.clone(),
            height: Cell::new(height),
            placed: Cell::new(false),
        }));
        paned.connect_notify_local(Some("position"), {
            let placement = placement.clone();
            move |paned, _| {
                if placement.0.placed.get() {
                    placement.0.height.set((paned.height() - paned.position()).max(PANEL_MIN));
                }
            }
        });
        placement
    }

    pub fn show(&self) {
        if self.0.panel.is_visible() {
            return;
        }
        self.0.panel.set_visible(true);
        // The paned has its size once it is laid out: the position is set then, counted from the bottom.
        let placement = self.clone();
        glib::idle_add_local_once(move || {
            let inner = &placement.0;
            let height = inner.paned.height();
            if height > 0 && inner.panel.is_visible() {
                let above = inner.top.measure(gtk::Orientation::Vertical, -1).0;
                inner.paned.set_position(height - inner.height.get().min(height - above).max(PANEL_MIN));
                inner.placed.set(true);
            }
        });
    }

    pub fn hide(&self) {
        self.0.placed.set(false);
        self.0.panel.set_visible(false);
    }
}

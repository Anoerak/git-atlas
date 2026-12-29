//! A card that rises when the pointer has rested on a widget for the delay in the settings, and goes when the pointer leaves it. It stays
//! while the pointer is on it, so its text can be read, and a press, a scroll or the widget leaving the screen closes it.

mod branch_card;
mod commit_card;
mod parts;

pub use branch_card::branch_card;
pub use commit_card::commit_card;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib};

/// How long the pointer may be off the widget before the card goes, so that it can cross the gap to the card.
const LEAVE_WAIT: Duration = Duration::from_millis(250);

/// After a press or a scroll closes the card, GTK still sends a motion event or two from the pointer that has not moved; the card
/// comes back only when the pointer has gone this far (in pixels) from where it was.
const MOVED: f64 = 4.0;

/// Gives the card for the widget the pointer is on, or nothing when it has none (the uncommitted row, a heading).
pub type Source = Box<dyn Fn(&gtk::Widget) -> Option<gtk::Widget>>;

/// Where a list keeps the function that gives the card of a thing by its name or hash, once the window has set it.
pub type Cards = Rc<RefCell<Option<Box<dyn Fn(&str) -> Option<gtk::Widget>>>>>;

struct State {
    widget: glib::WeakRef<gtk::Widget>,
    popover: RefCell<Option<gtk::Popover>>,
    pending: RefCell<Option<glib::SourceId>>,
    over_card: Cell<bool>,
    point: Cell<(f64, f64)>,
    // Where the pointer was when a press or a scroll closed the card; no card is raised until it has moved away from there.
    quiet: Cell<Option<(f64, f64)>>,
    /// In a list at the window's edge the card goes beside the row, not below it.
    sideways: bool,
    source: Source,
}

impl State {
    // A press or a scroll: the card goes, and stays away while the pointer stands still.
    fn dismiss(&self) {
        self.quiet.set(Some(self.point.get()));
        self.close();
    }

    fn moved(self: &Rc<Self>, x: f64, y: f64) {
        self.point.set((x, y));
        if let Some((from_x, from_y)) = self.quiet.get() {
            if (x - from_x).abs() + (y - from_y).abs() < MOVED {
                return;
            }
            self.quiet.set(None);
        }
        self.arm();
    }

    fn cancel(&self) {
        if let Some(id) = self.pending.take() {
            id.remove();
        }
    }

    // Every move starts the wait again, until the card is up.
    fn arm(self: &Rc<Self>) {
        let settings = crate::settings::shared();
        if !settings.hover_cards() || self.popover.borrow().is_some() {
            return;
        }
        self.cancel();
        let this = self.clone();
        let id = glib::timeout_add_local_once(Duration::from_millis(u64::from(settings.hover_delay())), move || {
            this.pending.take();
            this.rise();
        });
        self.pending.replace(Some(id));
    }

    fn rise(self: &Rc<Self>) {
        let Some(widget) = self.widget.upgrade() else { return };
        if !widget.is_mapped() || self.popover.borrow().is_some() {
            return;
        }
        let Some(card) = (self.source)(&widget) else { return };
        let popover = gtk::Popover::builder().autohide(false).has_arrow(true).child(&card).build();
        popover.add_css_class("hover-card");
        let (x, height) = (self.point.get().0 as i32, widget.height());
        if self.sideways {
            popover.set_position(gtk::PositionType::Right);
            popover.set_pointing_to(Some(&gdk::Rectangle::new(widget.width() - 1, 0, 1, height)));
        } else {
            popover.set_position(gtk::PositionType::Bottom);
            popover.set_pointing_to(Some(&gdk::Rectangle::new(x, 0, 1, height)));
        }
        let motion = gtk::EventControllerMotion::new();
        motion.connect_enter({
            let this = self.clone();
            move |_, _, _| {
                this.over_card.set(true);
                this.cancel();
            }
        });
        motion.connect_leave({
            let this = self.clone();
            move |_| {
                this.over_card.set(false);
                this.leave();
            }
        });
        popover.add_controller(motion);
        popover.set_parent(&widget);
        popover.popup();
        self.popover.replace(Some(popover));
    }

    fn leave(self: &Rc<Self>) {
        self.cancel();
        if self.popover.borrow().is_none() {
            return;
        }
        let this = self.clone();
        let id = glib::timeout_add_local_once(LEAVE_WAIT, move || {
            this.pending.take();
            if !this.over_card.get() {
                this.close();
            }
        });
        self.pending.replace(Some(id));
    }

    fn close(&self) {
        self.cancel();
        self.over_card.set(false);
        if let Some(popover) = self.popover.take() {
            popover.popdown();
            popover.unparent();
        }
    }
}

/// Gives `widget` a card. `source` is asked when the delay is over, so a recycled row gives the card of what it shows then.
pub fn attach(
    widget: &impl IsA<gtk::Widget>,
    sideways: bool,
    source: impl Fn(&gtk::Widget) -> Option<gtk::Widget> + 'static,
) {
    let widget = widget.as_ref();
    let state = Rc::new(State {
        widget: widget.downgrade(),
        popover: RefCell::default(),
        pending: RefCell::default(),
        over_card: Cell::new(false),
        point: Cell::new((0.0, 0.0)),
        quiet: Cell::new(None),
        sideways,
        source: Box::new(source),
    });
    let motion = gtk::EventControllerMotion::new();
    motion.connect_motion({
        let state = state.clone();
        move |_, x, y| state.moved(x, y)
    });
    motion.connect_leave({
        let state = state.clone();
        move |_| {
            state.quiet.set(None);
            state.leave();
        }
    });
    widget.add_controller(motion);
    // A press and a scroll close the card without taking the event from the widget.
    let press = gtk::GestureClick::new();
    press.set_propagation_phase(gtk::PropagationPhase::Capture);
    press.connect_pressed({
        let state = state.clone();
        move |_, _, _, _| state.dismiss()
    });
    widget.add_controller(press);
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    scroll.set_propagation_phase(gtk::PropagationPhase::Capture);
    scroll.connect_scroll({
        let state = state.clone();
        move |_, _, _| {
            state.dismiss();
            glib::Propagation::Proceed
        }
    });
    widget.add_controller(scroll);
    // A card must be let go of before the widget it hangs on is.
    widget.connect_unmap({
        let state = state.clone();
        move |_| state.close()
    });
    widget.connect_destroy(move |_| state.close());
}

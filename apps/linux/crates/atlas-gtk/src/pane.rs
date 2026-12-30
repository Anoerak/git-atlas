//! A button that shows and hides a side pane and remembers the choice. A press of it is the user's choice and is kept; the pane hiding
//! itself on a narrow window is not.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;

use crate::settings;

struct Link {
    binding: glib::Binding,
    split: glib::WeakRef<adw::OverlaySplitView>,
    collapsed: glib::SignalHandlerId,
}

/// The button and the setting behind it, and the pane the button works at the moment. A window with several repositories moves the
/// button from the pane of one to the pane of another.
pub struct Pane {
    button: gtk::ToggleButton,
    property: &'static str,
    link: RefCell<Option<Link>>,
}

impl Pane {
    /// `property` is the boolean setting that holds the choice, such as "commit-details".
    pub fn new(button: &gtk::ToggleButton, property: &'static str) -> Rc<Self> {
        let settings = settings::shared();
        button.set_active(settings.property::<bool>(property));
        let pane = Rc::new(Pane { button: button.clone(), property, link: RefCell::new(None) });
        button.connect_clicked(move |button| {
            let settings = settings::shared();
            settings.set_property(property, button.is_active());
            if let Err(message) = settings.save() {
                eprintln!("git-atlas: could not save the settings: {message}");
            }
        });
        // Another window changed it.
        let weak = Rc::downgrade(&pane);
        let id = Cell::new(Some(settings.connect_notify_local(Some(property), move |settings, _| {
            let Some(pane) = weak.upgrade() else { return };
            let collapsed = pane
                .link
                .borrow()
                .as_ref()
                .and_then(|link| link.split.upgrade())
                .is_some_and(|split| split.is_collapsed());
            if !collapsed {
                pane.button.set_active(settings.property::<bool>(property));
            }
        })));
        button.connect_destroy(move |_| {
            if let Some(id) = id.take() {
                settings::shared().disconnect(id);
            }
        });
        pane
    }

    /// Makes the button work `split`, and lets go of the pane it worked before.
    pub fn attach(&self, split: &adw::OverlaySplitView) {
        self.detach();
        // The pane takes the kept choice, unless the window is narrow and the pane is out of the way.
        let shown = if split.is_collapsed() {
            split.shows_sidebar()
        } else {
            settings::shared().property::<bool>(self.property)
        };
        self.button.set_active(shown);
        let binding = self.button.bind_property("active", split, "show-sidebar").bidirectional().sync_create().build();
        let property = self.property;
        // Going from narrow to wide again gives the pane back to the choice that was kept, whatever it was before the window narrowed.
        let collapsed = split.connect_collapsed_notify(move |split| {
            if split.is_collapsed() {
                return;
            }
            let split = split.downgrade();
            glib::idle_add_local_once(move || {
                if let Some(split) = split.upgrade() {
                    split.set_show_sidebar(settings::shared().property::<bool>(property));
                }
            });
        });
        self.link.replace(Some(Link { binding, split: split.downgrade(), collapsed }));
    }

    fn detach(&self) {
        if let Some(link) = self.link.take() {
            link.binding.unbind();
            if let Some(split) = link.split.upgrade() {
                split.disconnect(link.collapsed);
            }
        }
    }
}

/// For a button that has one pane for good.
pub fn bind(button: &gtk::ToggleButton, split: &adw::OverlaySplitView, property: &'static str) {
    let pane = Pane::new(button, property);
    pane.attach(split);
    let keep = RefCell::new(Some(pane));
    button.connect_destroy(move |_| drop(keep.take()));
}

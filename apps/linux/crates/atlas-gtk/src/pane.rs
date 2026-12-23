//! A button that shows and hides a side pane and remembers the choice. A press of it is the user's choice and is kept; the pane hiding
//! itself on a narrow window is not.

use std::cell::Cell;

use adw::prelude::*;
use gtk::glib;

use crate::settings;

/// `property` is the boolean setting that holds the choice, such as "commit-details".
pub fn bind(button: &gtk::ToggleButton, split: &adw::OverlaySplitView, property: &'static str) {
    let settings = settings::shared();
    button.set_active(settings.property::<bool>(property));
    button.bind_property("active", split, "show-sidebar").bidirectional().sync_create().build();
    button.connect_clicked(move |button| {
        let settings = settings::shared();
        settings.set_property(property, button.is_active());
        if let Err(message) = settings.save() {
            eprintln!("git-atlas: could not save the settings: {message}");
        }
    });
    // Going from narrow to wide again gives the pane back to the choice that was kept, whatever it was before the window narrowed.
    split.connect_collapsed_notify(move |split| {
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
    // Another window changed it.
    let (weak, split) = (button.downgrade(), split.downgrade());
    let id = Cell::new(Some(settings.connect_notify_local(Some(property), move |settings, _| {
        if let (Some(button), Some(split)) = (weak.upgrade(), split.upgrade())
            && !split.is_collapsed()
        {
            button.set_active(settings.property::<bool>(property));
        }
    })));
    button.connect_destroy(move |_| {
        if let Some(id) = id.take() {
            settings::shared().disconnect(id);
        }
    });
}

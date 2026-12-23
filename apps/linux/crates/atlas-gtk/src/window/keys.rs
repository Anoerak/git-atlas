//! The keys of the panels: the sidebar, the details beside the list, the diff or conversation under it, and the commit box.

use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, gio, glib};

use super::Ui;
use crate::panels::{Panel, focus_body, focus_soon, holds_focus};
use crate::sidebar::Place;

pub(super) fn register(ui: &Ui) {
    let entry = |name: &str, run: fn(&Ui)| {
        let weak = ui.downgrade();
        gio::ActionEntry::builder(name)
            .activate(move |_: &adw::ApplicationWindow, _, _| {
                if let Some(ui) = weak.upgrade() {
                    run(&ui);
                }
            })
            .build()
    };
    ui.window.add_action_entries([
        entry("panel-sidebar", Ui::press_sidebar),
        entry("panel-details", Ui::press_details),
        entry("panel-bottom", Ui::press_bottom),
        entry("focus-commit", Ui::focus_commit),
    ]);
    // Escape in the commit box gives the keyboard back to the files.
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
        let weak = ui.downgrade();
        move |_, key, _, _| match (key == gdk::Key::Escape, weak.upgrade()) {
            (true, Some(ui)) => {
                ui.changes.focus_list();
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    ui.changes.commit_box().widget().add_controller(keys);
}

impl Ui {
    /// Puts the keyboard back on the list of the page that shows.
    fn home(&self) {
        match self.place.get() {
            Place::Graph => self.table.focus(),
            Place::Changes => self.changes.focus_list(),
            Place::Pulls(_) | Place::Inbox => self.pulls.focus_main(),
        }
    }

    fn press_sidebar(&self) {
        let (split, shown, sidebar) = (self.split.clone(), self.split.clone(), self.sidebar.clone());
        Panel::new(self.sidebar.widget(), move || shown.shows_sidebar(), move |on| split.set_show_sidebar(on), move || sidebar.focus()).press(|| self.home());
    }

    fn press_details(&self) {
        let panel = match self.place.get() {
            Place::Graph => self.graph.details_panel(&self.details),
            Place::Pulls(_) | Place::Inbox => self.pulls.details_panel(),
            // The Changes page has no column of details: its file is shown under the list.
            Place::Changes => return,
        };
        panel.press(|| self.home());
    }

    fn press_bottom(&self) {
        let panel = match self.place.get() {
            Place::Graph => self.graph.bottom_panel(),
            Place::Changes => self.changes.bottom_panel(),
            Place::Pulls(_) | Place::Inbox => self.pulls.bottom_panel(),
        };
        panel.press(|| self.home());
    }

    /// Goes to the Changes page and puts the cursor in the message; with the cursor there already, back to the files.
    fn focus_commit(&self) {
        if !self.loaded.get() {
            return;
        }
        let commit = self.changes.commit_box().widget().clone();
        if self.place.get() == Place::Changes && holds_focus(&commit) {
            return self.changes.focus_list();
        }
        self.go(Place::Changes);
        focus_soon(Rc::new(move || focus_body(&commit)));
    }
}

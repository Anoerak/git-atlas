//! The keys of the panels: the sidebar, the details beside the list, the diff or conversation under it, and the commit box; and the
//! keys that go from one repository of the window to the next.

use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;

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
        entry("open-repository", |ui| crate::open::choose(&ui.ctx, ui)),
        entry("next-repository", |ui| ui.select_step(1)),
        entry("previous-repository", |ui| ui.select_step(-1)),
    ]);
}

impl Ui {
    /// Puts the keyboard back on the list of the page that shows.
    fn home(&self) {
        match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.table.focus(),
            (Place::Changes, Some(view)) => view.changes.focus_list(),
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.focus_main(),
            (Place::Graph | Place::Changes, None) => {
                self.sidebar.focus();
            }
        }
    }

    fn press_sidebar(&self) {
        let (split, shown, sidebar) = (self.split.clone(), self.split.clone(), self.sidebar.clone());
        Panel::new(self.sidebar.widget(), move || shown.shows_sidebar(), move |on| split.set_show_sidebar(on), move || sidebar.focus()).press(|| self.home());
    }

    fn press_details(&self) {
        let panel = match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.graph.details_panel(&self.details),
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.details_panel(),
            // The Changes page has no column of details: its file is shown under the list.
            (Place::Graph | Place::Changes, _) => return,
        };
        panel.press(|| self.home());
    }

    fn press_bottom(&self) {
        let panel = match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.graph.bottom_panel(),
            (Place::Changes, Some(view)) => view.changes.bottom_panel(),
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.bottom_panel(),
            (Place::Graph | Place::Changes, None) => return,
        };
        panel.press(|| self.home());
    }

    /// Goes to the Changes page and puts the cursor in the message; with the cursor there already, back to the files.
    fn focus_commit(&self) {
        let Some(view) = self.current().filter(|view| view.loaded()) else { return };
        let commit = view.changes.commit_box().widget().clone();
        if self.place.get() == Place::Changes && holds_focus(&commit) {
            return view.changes.focus_list();
        }
        self.go(Place::Changes);
        focus_soon(Rc::new(move || focus_body(&commit)));
    }
}

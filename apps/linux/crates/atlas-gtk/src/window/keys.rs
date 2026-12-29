//! The keys of the panels: the sidebar, the details beside the list, the diff or conversation under it, and the commit box; and the
//! keys that go from one repository of the window to the next.

use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;

use super::Ui;
use crate::panels::{Panel, focus_body, focus_soon, holds_focus};
use crate::remote_bar::Kind;
use crate::sidebar::Place;

/// The lists about the history that the main menu opens.
enum Tool {
    Reflog,
    LostFound,
    Health,
}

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
        entry("write-message", |ui| {
            if let Some(view) = ui.current().filter(|view| view.loaded() && ui.place.get() == Place::Changes) {
                view.changes.commit_box().write();
            }
        }),
        entry("continue-operation", |ui| ui.operation_run(false)),
        entry("abort-operation", |ui| ui.operation_run(true)),
        entry("fetch", |ui| ui.remote_run(Kind::Fetch)),
        entry("pull", |ui| ui.remote_run(Kind::Pull)),
        entry("push", |ui| ui.remote_run(Kind::Push)),
        entry("undo-reflog", |ui| ui.tool_run(Tool::Reflog)),
        entry("lost-found", |ui| ui.tool_run(Tool::LostFound)),
        entry("branch-health", |ui| ui.tool_run(Tool::Health)),
        entry("open-pull-request", |ui| {
            if let Some(view) = ui.current().filter(|view| view.loaded() && ui.place.get().is_git()) {
                crate::live::open_pull(view.live_id());
            }
        }),
        entry("release-notes", |ui| {
            if let Some(view) = ui.current().filter(|view| view.loaded() && ui.place.get().is_git()) {
                crate::live::release_notes(view.live_id());
            }
        }),
        entry("open-repository", |ui| crate::open::choose(&ui.ctx, ui)),
        entry("scan-folder", |ui| crate::open::scan(&ui.ctx, ui)),
        entry("next-repository", |ui| ui.select_step(1)),
        entry("previous-repository", |ui| ui.select_step(-1)),
    ]);
}

impl Ui {
    /// Fetch, Pull or Push for the repository shown, on the pages of a repository.
    fn remote_run(&self, kind: Kind) {
        if let Some(view) = self.current().filter(|view| view.loaded() && self.place.get().is_git()) {
            crate::live::sync(view.live_id(), kind);
        }
    }

    /// Opens one of the lists about the history of the repository shown.
    fn tool_run(&self, tool: Tool) {
        if let Some(view) = self.current().filter(|view| view.loaded() && self.place.get().is_git()) {
            match tool {
                Tool::Reflog => crate::live::reflog(view.live_id()),
                Tool::LostFound => crate::live::lost_found(view.live_id()),
                Tool::Health => crate::live::health(view.live_id()),
            }
        }
    }

    /// Continues or aborts the stopped merge, rebase, cherry-pick or revert of the repository shown.
    fn operation_run(&self, abort: bool) {
        if let Some(view) = self.current().filter(|view| view.loaded() && self.place.get().is_git()) {
            crate::live::operation(view.live_id(), abort);
        }
    }

    /// Puts the keyboard back on the list of the page that shows.
    fn home(&self) {
        match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.table.focus(),
            (Place::Changes, Some(view)) => view.changes.focus_list(),
            (Place::Compare, Some(view)) => {
                view.compare.focus();
            }
            (Place::Search, Some(view)) => {
                view.search.focus();
            }
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.focus_main(),
            (Place::Graph | Place::Changes | Place::Compare | Place::Search, None) => {
                self.sidebar.focus();
            }
        }
    }

    fn press_sidebar(&self) {
        let (split, shown, sidebar) = (self.split.clone(), self.split.clone(), self.sidebar.clone());
        Panel::new(
            self.sidebar.widget(),
            move || shown.shows_sidebar(),
            move |on| split.set_show_sidebar(on),
            move || sidebar.focus(),
        )
        .press(|| self.home());
    }

    fn press_details(&self) {
        let panel = match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.graph.details_panel(&self.details),
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.details_panel(),
            // The other pages of a repository have no column of details: a file is shown under the list.
            (Place::Graph | Place::Changes | Place::Compare | Place::Search, _) => return,
        };
        panel.press(|| self.home());
    }

    fn press_bottom(&self) {
        let panel = match (self.place.get(), self.current()) {
            (Place::Graph, Some(view)) => view.graph.bottom_panel(),
            (Place::Changes, Some(view)) => view.changes.bottom_panel(),
            (Place::Compare, Some(view)) => view.compare.bottom_panel(),
            (Place::Pulls(_) | Place::Inbox, _) => self.pulls.bottom_panel(),
            (Place::Search, _) | (Place::Graph | Place::Changes | Place::Compare, None) => return,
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

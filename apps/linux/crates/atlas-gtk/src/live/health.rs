//! Branch health: finished and abandoned branches, oldest first, to delete together. The list is read off the UI thread, filtered and
//! ticked in the dialog, and deleted through the same queue as every other write.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::health_actions::{delete_question, deletion_blocked};
use atlas_core::health_model::{
    DeleteItem, HealthData, HealthFilter, HealthKind, HealthView, count_filters, ticked_branches, visible_branches,
};
use atlas_core::health_read::read_health;
use atlas_core::{ActionError, Git};
use gtk::{gio, glib};

use super::Live;
use super::actions::{Job, enqueue};
use super::health_row;
use crate::i18n::{n_, tr, tr_f, tr_nf};
use crate::ref_prompts::confirm;

const LOCAL_NOTE: &str = n_(
    "Branches that are checked out, main or release branches cannot be ticked. Git Atlas asks once before it deletes.",
);
const REMOTE_NOTE: &str =
    n_("Deleting a remote branch removes it on the remote for everyone. Git Atlas asks once before it does.");

struct State {
    data: Option<HealthData>,
    view: HealthView,
    selected: HashSet<String>,
    wanted_base: Option<String>,
    failure: Option<String>,
}

struct Dialog {
    live: Rc<Live>,
    dialog: adw::Dialog,
    state: RefCell<State>,
    intro: gtk::Label,
    note: gtk::Label,
    kinds: [gtk::ToggleButton; 2],
    filters: Vec<(HealthFilter, gtk::ToggleButton)>,
    base: gtk::MenuButton,
    base_list: gtk::Box,
    base_pop: gtk::Popover,
    all: gtk::CheckButton,
    shown: gtk::Label,
    list: gtk::Box,
    delete: gtk::Button,
    // Set while the widgets are changed by the code, so that this does not count as the person's choice.
    quiet: Cell<bool>,
}

pub(super) fn open(live: &Rc<Live>) {
    let dialog = Dialog::build(live);
    let weak = Rc::downgrade(&dialog);
    *live.health.borrow_mut() = Some(Rc::new(move || {
        if let Some(dialog) = weak.upgrade() {
            dialog.load();
        }
    }));
    // The widgets reach the state through weak links, so something must own it while the dialog shows: this closure, until it closes.
    let owner = Rc::downgrade(live);
    let keep = RefCell::new(Some(dialog.clone()));
    dialog.dialog.connect_closed(move |_| {
        keep.borrow_mut().take();
        if let Some(live) = owner.upgrade() {
            *live.health.borrow_mut() = None;
        }
    });
    dialog.dialog.present(Some(&live.ui.window));
    dialog.load();
}

fn toggle(text: &str, group: Option<&gtk::ToggleButton>) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::builder().label(tr(text)).build();
    button.set_group(group);
    button
}

impl Dialog {
    fn build(live: &Rc<Live>) -> Rc<Self> {
        let dialog = adw::Dialog::builder().title(tr("Branch health")).content_width(780).content_height(580).build();
        let close = gtk::Button::with_label(&tr("Close"));
        let delete =
            gtk::Button::builder().label(tr("Delete")).css_classes(["destructive-action"]).sensitive(false).build();
        let header = adw::HeaderBar::builder().show_start_title_buttons(false).show_end_title_buttons(false).build();
        header.pack_start(&close);
        header.pack_end(&delete);

        let intro = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label"])
            .margin_start(14)
            .margin_end(14)
            .margin_top(8)
            .build();
        let branches = toggle(&tr("Branches"), None);
        let remotes = toggle(&tr("Remote"), Some(&branches));
        branches.set_active(true);
        let kind_box = gtk::Box::builder().css_classes(["linked"]).build();
        kind_box.append(&branches);
        kind_box.append(&remotes);
        let query = gtk::SearchEntry::builder().placeholder_text(tr("Filter by name")).hexpand(true).build();
        let base = gtk::MenuButton::builder().tooltip_text(tr("The branch the others are compared with")).build();
        let base_list = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let base_pop = gtk::Popover::builder()
            .child(
                &gtk::ScrolledWindow::builder()
                    .child(&base_list)
                    .max_content_height(320)
                    .propagate_natural_height(true)
                    .min_content_width(240)
                    .build(),
            )
            .build();
        base.set_popover(Some(&base_pop));
        let top = gtk::Box::builder().spacing(10).margin_start(14).margin_end(14).build();
        top.append(&kind_box);
        top.append(&query);
        top.append(&base);

        let filter_box = gtk::Box::builder()
            .css_classes(["linked"])
            .margin_start(14)
            .margin_end(14)
            .halign(gtk::Align::Start)
            .build();
        let mut filters: Vec<(HealthFilter, gtk::ToggleButton)> = Vec::new();
        for filter in HealthFilter::ALL {
            let button = toggle(filter.label(), filters.first().map(|(_, first)| first));
            button.set_tooltip_text(Some(&match filter {
                HealthFilter::Stale => tr_f!("No commit for {days} days", days = atlas_core::health_model::STALE_DAYS),
                _ => tr(&filter.tip()),
            }));
            filter_box.append(&button);
            filters.push((filter, button));
        }
        filters[0].1.set_active(true);

        let all = gtk::CheckButton::builder().tooltip_text(tr("Tick every branch in view that can be deleted")).build();
        all.update_property(&[gtk::accessible::Property::Label(&tr("Select all branches in view"))]);
        let shown = gtk::Label::builder().xalign(0.0).css_classes(["dim-label", "caption"]).build();
        let bar =
            gtk::Box::builder().spacing(10).margin_start(14).margin_end(14).margin_top(4).margin_bottom(4).build();
        bar.append(&all);
        bar.append(&shown);
        let list = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let scroll = gtk::ScrolledWindow::builder()
            .child(&list)
            .vexpand(true)
            .focusable(false)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();
        let note = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .css_classes(["dim-label", "caption"])
            .margin_start(14)
            .margin_end(14)
            .margin_top(6)
            .margin_bottom(8)
            .build();

        let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
        for part in [
            intro.upcast_ref::<gtk::Widget>(),
            top.upcast_ref(),
            filter_box.upcast_ref(),
            gtk::Separator::new(gtk::Orientation::Horizontal).upcast_ref(),
            bar.upcast_ref(),
            scroll.upcast_ref(),
            note.upcast_ref(),
        ] {
            body.append(part);
        }
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&body));
        dialog.set_child(Some(&view));
        // The button is in the title bar, out of the way of a keyboard: Ctrl+Return presses it from any field.
        let keys = gtk::ShortcutController::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let pressed = delete.clone();
        keys.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("<Primary>Return"),
            Some(gtk::CallbackAction::new(move |_, _| {
                if pressed.is_sensitive() {
                    pressed.emit_clicked();
                }
                glib::Propagation::Stop
            })),
        ));
        view.add_controller(keys);

        let this = Rc::new(Self {
            live: live.clone(),
            dialog: dialog.clone(),
            state: RefCell::new(State {
                data: None,
                view: HealthView::default(),
                selected: HashSet::new(),
                wanted_base: None,
                failure: None,
            }),
            intro,
            note,
            kinds: [branches, remotes],
            filters,
            base,
            base_list,
            base_pop,
            all,
            shown,
            list,
            delete,
            quiet: Cell::new(false),
        });
        this.wire(&close, &query);
        this
    }

    fn wire(self: &Rc<Self>, close: &gtk::Button, query: &gtk::SearchEntry) {
        let dialog = self.dialog.clone();
        close.connect_clicked(move |_| {
            dialog.close();
        });
        for (index, button) in self.kinds.iter().enumerate() {
            let this = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                if let Some(this) = this.upgrade().filter(|this| button.is_active() && !this.quiet.get()) {
                    this.state.borrow_mut().view.kind =
                        if index == 0 { HealthKind::Branch } else { HealthKind::Remote };
                    this.redraw();
                }
            });
        }
        for (filter, button) in &self.filters {
            let (this, filter) = (Rc::downgrade(self), *filter);
            button.connect_toggled(move |button| {
                if let Some(this) = this.upgrade().filter(|this| button.is_active() && !this.quiet.get()) {
                    this.state.borrow_mut().view.filter = filter;
                    this.redraw();
                }
            });
        }
        let this = Rc::downgrade(self);
        query.connect_search_changed(move |entry| {
            if let Some(this) = this.upgrade() {
                this.state.borrow_mut().view.query = entry.text().to_string();
                this.redraw();
            }
        });
        let this = Rc::downgrade(self);
        self.all.connect_toggled(move |check| {
            let Some(this) = this.upgrade().filter(|this| !this.quiet.get()) else { return };
            this.tick_all(check.is_active());
        });
        let this = Rc::downgrade(self);
        self.delete.connect_clicked(move |_| {
            if let Some(this) = this.upgrade() {
                this.delete_ticked();
            }
        });
    }

    // The list is read again, with the base the person chose.
    fn load(self: &Rc<Self>) {
        let (root, cancel, wanted) =
            (self.live.root.clone(), self.live.cancel.clone(), self.state.borrow().wanted_base.clone());
        let this = self.clone();
        glib::spawn_future_local(async move {
            let now = glib::real_time() / 1_000_000;
            let read =
                gio::spawn_blocking(move || read_health(&Git::new(root).with_cancel(cancel), wanted.as_deref(), now))
                    .await;
            if this.live.cancel.is_cancelled() {
                return;
            }
            {
                let mut state = this.state.borrow_mut();
                match read {
                    Ok(Ok(data)) => {
                        // A branch that vanished (deleted elsewhere) cannot stay ticked.
                        let known: HashSet<&String> = data.branches.iter().map(|branch| &branch.full_name).collect();
                        state.selected.retain(|name| known.contains(name));
                        state.data = Some(data);
                        state.failure = None;
                    }
                    Ok(Err(error)) => state.failure = Some(error.message()),
                    Err(_) => state.failure = Some(tr("The list could not be read.")),
                }
            }
            this.redraw();
        });
    }

    fn redraw(self: &Rc<Self>) {
        self.quiet.set(true);
        self.draw();
        self.quiet.set(false);
        self.footer();
    }

    fn draw(self: &Rc<Self>) {
        let state = self.state.borrow();
        while let Some(row) = self.list.first_child() {
            self.list.remove(&row);
        }
        let Some(data) = &state.data else {
            self.intro.set_text("");
            self.note.set_text(&tr(if state.view.kind == HealthKind::Remote { REMOTE_NOTE } else { LOCAL_NOTE }));
            if let Some(text) = &state.failure {
                self.list.append(&message(text, true));
            } else {
                self.list.append(&message(&tr("Reading the branches…"), false));
            }
            return;
        };
        self.intro.set_text(&if data.base.is_some() {
            tr("Find finished and abandoned branches, oldest first, and delete them together.")
        } else {
            tr("No main branch was found, so nothing can be called merged. Choose a branch to compare with.")
        });
        self.note.set_text(&tr(if state.view.kind == HealthKind::Remote { REMOTE_NOTE } else { LOCAL_NOTE }));
        for (index, kind) in [HealthKind::Branch, HealthKind::Remote].into_iter().enumerate() {
            let count = data.branches.iter().filter(|branch| branch.kind == kind).count();
            self.kinds[index].set_label(&format!("{} {count}", if index == 0 { tr("Branches") } else { tr("Remote") }));
            self.kinds[index].set_active(state.view.kind == kind);
        }
        let of_kind: Vec<_> = data.branches.iter().filter(|branch| branch.kind == state.view.kind).cloned().collect();
        let counts = count_filters(&of_kind);
        for (filter, button) in &self.filters {
            let count = counts.iter().find(|(each, _)| each == filter).map_or(0, |(_, count)| *count);
            button.set_label(&format!("{} {count}", tr(filter.label())));
            button.set_active(state.view.filter == *filter);
        }
        let base_text = data.base.clone().unwrap_or_else(|| tr("none"));
        self.base.set_label(&tr_f!("Compared with {base}", base = base_text));
        self.fill_bases(data);
        let rows = visible_branches(&data.branches, &state.view);
        if rows.is_empty() {
            self.list.append(&message(&tr("No branches match."), false));
        }
        let (now, zone) = (glib::real_time() / 1_000_000, glib::TimeZone::local());
        let base = data.base.clone().unwrap_or_else(|| tr("the main branch"));
        for branch in rows {
            let this = Rc::downgrade(self);
            let name = branch.full_name.clone();
            self.list.append(&health_row::build(
                branch,
                &base,
                state.selected.contains(&branch.full_name),
                now,
                &zone,
                move |on| {
                    let Some(this) = this.upgrade().filter(|this| !this.quiet.get()) else { return };
                    {
                        let mut state = this.state.borrow_mut();
                        if on {
                            state.selected.insert(name.clone());
                        } else {
                            state.selected.remove(&name);
                        }
                    }
                    this.footer();
                },
            ));
        }
    }

    fn fill_bases(self: &Rc<Self>, data: &HealthData) {
        while let Some(row) = self.base_list.first_child() {
            self.base_list.remove(&row);
        }
        let mut options: Vec<(String, Option<String>)> = vec![(tr("Automatic"), None)];
        for kind in [HealthKind::Branch, HealthKind::Remote] {
            options.extend(
                data.branches
                    .iter()
                    .filter(|branch| branch.kind == kind)
                    .map(|branch| (branch.name.clone(), Some(branch.name.clone()))),
            );
        }
        for (label, base) in options {
            let button = gtk::Button::builder().label(&label).css_classes(["flat"]).build();
            if let Some(child) = button.child().and_downcast::<gtk::Label>() {
                child.set_xalign(0.0);
            }
            let this = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(this) = this.upgrade() else { return };
                this.base_pop.popdown();
                {
                    let mut state = this.state.borrow_mut();
                    state.wanted_base = base.clone();
                    state.data = None;
                }
                this.redraw();
                this.load();
            });
            self.base_list.append(&button);
        }
    }

    // What the footer says follows the ticks, which do not redraw the rows.
    fn footer(self: &Rc<Self>) {
        let state = self.state.borrow();
        let Some(data) = &state.data else {
            self.delete.set_sensitive(false);
            self.shown.set_text("");
            return;
        };
        let rows = visible_branches(&data.branches, &state.view);
        let deletable = rows.iter().filter(|branch| branch.is_deletable()).count();
        let ticked = ticked_branches(&data.branches, &state.view, &state.selected);
        self.quiet.set(true);
        self.all.set_active(deletable > 0 && ticked.len() == deletable);
        self.all.set_sensitive(deletable > 0);
        self.quiet.set(false);
        self.shown
            .set_text(&tr_f!("{count} in view", count = tr_nf!("{count} branch", "{count} branches", rows.len())));
        self.delete.set_label(&if ticked.is_empty() {
            tr("Delete")
        } else {
            tr_f!("Delete {count}", count = ticked.len())
        });
        self.delete.set_sensitive(!ticked.is_empty());
        let unmerged = ticked.iter().filter(|branch| !branch.merged).count();
        self.delete.set_tooltip_text(Some(&if ticked.is_empty() {
            tr("Tick the branches to delete")
        } else if unmerged > 0 {
            tr_f!(
                "{count} of them have commits that {base} does not have",
                count = unmerged,
                base = data.base.clone().unwrap_or_else(|| tr("the main branch"))
            )
        } else {
            tr("Delete the ticked branches")
        }));
    }

    fn tick_all(self: &Rc<Self>, on: bool) {
        {
            let mut state = self.state.borrow_mut();
            let Some(data) = &state.data else { return };
            let names: Vec<String> = visible_branches(&data.branches, &state.view)
                .iter()
                .filter(|branch| branch.is_deletable())
                .map(|branch| branch.full_name.clone())
                .collect();
            for name in names {
                if on {
                    state.selected.insert(name);
                } else {
                    state.selected.remove(&name);
                }
            }
        }
        self.redraw();
    }

    fn delete_ticked(self: &Rc<Self>) {
        let (items, base) = {
            let state = self.state.borrow();
            let Some(data) = &state.data else { return };
            (
                ticked_branches(&data.branches, &state.view, &state.selected)
                    .into_iter()
                    .map(DeleteItem::of)
                    .collect::<Vec<_>>(),
                data.base.clone(),
            )
        };
        let this = self.clone();
        glib::spawn_future_local(async move {
            let (root, cancel, checked, wanted) =
                (this.live.root.clone(), this.live.cancel.clone(), items.clone(), base.clone());
            let blocked = gio::spawn_blocking(move || {
                deletion_blocked(&Git::new(root).with_cancel(cancel), &checked, wanted.as_deref())
            })
            .await;
            if this.live.cancel.is_cancelled() {
                return;
            }
            match blocked {
                Ok(Some(text)) => return this.live.ui.toast(&text),
                Ok(None) => {}
                Err(_) => {
                    return this.live.ui.toast(&ActionError::refused(tr("The action stopped unexpectedly.")).message());
                }
            }
            let question = delete_question(&items, base.as_deref());
            // The question is asked over the dialog, which stays: the list reads again when the run is over.
            if confirm(&this.live.ui, &question.heading, &question.detail, &tr(question.verb), true).await
                && !this.live.cancel.is_cancelled()
            {
                this.state.borrow_mut().selected.clear();
                enqueue(&this.live, Job::DeleteBranches(items));
                this.redraw();
            }
        });
    }
}

fn message(text: &str, failing: bool) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .margin_top(20)
        .margin_bottom(20)
        .margin_start(14)
        .margin_end(14)
        .css_classes(["dim-label"])
        .build();
    if failing {
        label.add_css_class("tone-failing");
    }
    label
}

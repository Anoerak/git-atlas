//! The rows of the editor: one widget for each commit, kept for as long as the editor is open and updated when the plan changes,
//! so that a pick in a menu or a move does not rebuild the list under the pointer.

use std::collections::HashMap;
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::commit::short_hash;
use atlas_core::rebase_actions::{ACTION_LIST, action_info};
use atlas_core::rebase_model::{RebaseAction, RebaseCommit};
use atlas_core::rebase_rows::{RowKind, RowModel, RowStatus};

use super::drop::drag_source;
use super::look::action_icon;
use super::message;
use super::state::{Edit, State};
use crate::i18n::{tr, tr_nf};
use crate::icons;

pub(super) struct RowView {
    row: gtk::ListBoxRow,
    handle: gtk::Image,
    action: gtk::MenuButton,
    action_icon: gtk::Image,
    action_label: gtk::Label,
    skipped: gtk::Label,
    subject: gtk::Label,
    note: gtk::Label,
    message: gtk::MenuButton,
    status: gtk::Image,
}

fn small(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder().xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End).css_classes(classes.to_vec()).build()
}

/// The button that shows the action of a row and opens the menu of actions, made when it is first pressed.
struct ActionMenu {
    button: gtk::MenuButton,
    icon: gtk::Image,
    label: gtk::Label,
}

fn action_menu(hash: &str, send: Rc<dyn Fn(Edit)>) -> ActionMenu {
    let icon = gtk::Image::new();
    let label = gtk::Label::builder().xalign(0.0).hexpand(true).build();
    let face = gtk::Box::builder().spacing(6).build();
    face.append(&icon);
    face.append(&label);
    let button = gtk::MenuButton::builder().child(&face).css_classes(["flat"]).width_request(116).build();
    let hash = hash.to_string();
    button.set_create_popup_func(move |button| {
        let popover = gtk::Popover::new();
        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).margin_top(4).margin_bottom(4).build();
        for info in ACTION_LIST {
            let words = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
            words.append(&gtk::Label::builder().label(tr(info.label)).xalign(0.0).build());
            words.append(&gtk::Label::builder().label(tr(info.hint)).xalign(0.0).css_classes(["convo-dim"]).build());
            let content = gtk::Box::builder().spacing(10).build();
            content.append(&gtk::Image::from_icon_name(action_icon(info.action)));
            content.append(&words);
            let item = gtk::Button::builder().child(&content).css_classes(["flat"]).build();
            let (send, hash, closing) = (send.clone(), hash.clone(), popover.clone());
            item.connect_clicked(move |_| {
                closing.popdown();
                send(Edit::Action(hash.clone(), info.action));
            });
            column.append(&item);
        }
        // The keyboard starts on the first action, never on Drop, so that Return right after opening the menu changes nothing by chance.
        let first = column.first_child();
        popover.connect_map(move |_| {
            if let Some(first) = &first {
                first.grab_focus();
            }
        });
        popover.set_child(Some(&column));
        button.set_popover(Some(&popover));
    });
    ActionMenu { button, icon, label }
}

impl RowView {
    fn new(commit: &RebaseCommit, send: Rc<dyn Fn(Edit)>, current: Rc<dyn Fn(&str) -> String>) -> Self {
        let ActionMenu { button: action, icon: action_icon, label: action_label } =
            action_menu(&commit.hash, send.clone());
        let handle = gtk::Image::builder().icon_name("list-drag-handle-symbolic").css_classes(["convo-dim"]).build();
        let skipped = gtk::Label::builder()
            .label(tr("Skipped"))
            .xalign(0.0)
            .width_request(116)
            .css_classes(["convo-dim"])
            .visible(false)
            .build();
        let subject = small(&[]);
        let note = small(&["convo-dim"]);
        let words = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        words.append(&subject);
        words.append(&note);
        let pushed = icons::image(icons::CLOUD, 14);
        pushed.set_tooltip_text(Some(&tr("Already on the upstream branch, so changing it needs a force push")));
        pushed.add_css_class("convo-dim");
        pushed.set_visible(commit.pushed);
        let message = message::button(commit, current, send);
        let status = gtk::Image::new();
        let hash =
            gtk::Label::builder().label(short_hash(&commit.hash)).css_classes(["monospace", "convo-dim"]).build();

        let line = gtk::Box::builder().spacing(10).margin_top(5).margin_bottom(5).margin_start(8).margin_end(8).build();
        for part in [
            handle.upcast_ref::<gtk::Widget>(),
            action.upcast_ref(),
            skipped.upcast_ref(),
            words.upcast_ref(),
            pushed.upcast_ref(),
            message.upcast_ref(),
            status.upcast_ref(),
            hash.upcast_ref(),
        ] {
            line.append(part);
        }
        let row = gtk::ListBoxRow::builder().child(&line).css_classes(["rebase-row"]).build();
        Self { row, handle, action, action_icon, action_label, skipped, subject, note, message, status }
    }

    fn update(&self, model: &RowModel, commit: &RebaseCommit) {
        let locked = model.kind == RowKind::Locked;
        self.row.set_selectable(!locked);
        self.action.set_visible(!locked);
        self.skipped.set_visible(locked);
        self.handle.set_opacity(if locked { 0.0 } else { 1.0 });
        if let Some(action) = model.action {
            let info = action_info(action);
            self.action_icon.set_icon_name(Some(action_icon(action)));
            self.action_label.set_label(&tr(info.label));
            self.action.set_tooltip_text(Some(&tr(info.hint)));
            let text = format!("{}: {}", model.subject, tr(info.label));
            self.action.update_property(&[gtk::accessible::Property::Label(&text)]);
        }
        let dropped = model.action == Some(RebaseAction::Drop);
        self.subject.set_label(&model.subject);
        toggle(&self.subject, "rebase-dropped", dropped);
        toggle(&self.subject, "convo-dim", locked);
        toggle(&self.row, "rebase-melting", model.join_down);
        let counts = || {
            let files = tr_nf!("{count} file", "{count} files", commit.files);
            format!("{files}  +{} \u{2212}{}", commit.additions, commit.deletions)
        };
        self.note.set_label(&model.note.clone().unwrap_or_else(counts));
        toggle(&self.note, "tone-failing", model.warn);
        toggle(&self.note, "convo-dim", !model.warn);

        let reword = model.action == Some(RebaseAction::Reword) || model.join_up;
        self.message.set_visible(reword);
        let hint = if model.edited { tr("Edit the new message") } else { tr("Write a new message") };
        self.message.set_tooltip_text(Some(&hint));
        self.message.update_property(&[gtk::accessible::Property::Label(&format!("{hint}: {}", model.subject))]);

        self.status.set_visible(model.status != RowStatus::None);
        let (icon, tip) = match model.status {
            RowStatus::Ok => ("object-select-symbolic", tr("Applies cleanly")),
            _ => ("dialog-warning-symbolic", model.note.clone().unwrap_or_default()),
        };
        self.status.set_icon_name(Some(icon));
        self.status.set_tooltip_text(Some(&tip));
        toggle(&self.status, "tone-passing", model.status == RowStatus::Ok);
        toggle(&self.status, "tone-failing", model.status == RowStatus::Warn);
    }
}

fn toggle(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

/// The list and the widgets of its rows, by hash.
pub(super) struct RowList {
    list: gtk::ListBox,
    views: HashMap<String, RowView>,
    /// The hashes in the order the list shows them.
    order: Vec<String>,
}

impl RowList {
    pub fn new(
        list: &gtk::ListBox,
        state: &State,
        send: Rc<dyn Fn(Edit)>,
        current: Rc<dyn Fn(&str) -> String>,
    ) -> Self {
        let mut views = HashMap::new();
        for commit in &state.source.commits {
            let view = RowView::new(commit, send.clone(), current.clone());
            if state.plan.actions.contains_key(&commit.hash) {
                drag_source(&view.row, &commit.hash);
            }
            views.insert(commit.hash.clone(), view);
        }
        Self { list: list.clone(), views, order: Vec::new() }
    }

    /// Shows the rows of the plan: changes what each says, and moves a row only when the order is not the one shown.
    pub fn sync(&mut self, state: &State) {
        let models = state.rows();
        let wanted: Vec<String> = models.iter().map(|model| model.hash.clone()).collect();
        for model in &models {
            if let (Some(view), Some(commit)) = (self.views.get(&model.hash), state.index.get(&model.hash)) {
                view.update(model, commit);
            }
        }
        if wanted == self.order {
            return;
        }
        let selected = self.list.selected_row();
        for (at, hash) in wanted.iter().enumerate() {
            let Some(view) = self.views.get(hash) else { continue };
            let at = at as i32;
            if self.list.row_at_index(at).as_ref() == Some(&view.row) {
                continue;
            }
            if view.row.parent().is_some() {
                self.list.remove(&view.row);
            }
            self.list.insert(&view.row, at);
        }
        if let Some(row) = selected {
            // A row taken out of the list keeps its own selected flag, and selecting a row that thinks it is selected does nothing.
            self.list.unselect_all();
            self.list.select_row(Some(&row));
            // Taking the row out dropped the keyboard focus, and it can only come back once the row is placed again.
            gtk::glib::idle_add_local_once(move || {
                row.grab_focus();
            });
        }
        self.order = wanted;
    }

    /// The row that is selected, by hash.
    pub fn selected(&self) -> Option<String> {
        let row = self.list.selected_row()?;
        self.views.iter().find(|(_, view)| view.row == row).map(|(hash, _)| hash.clone())
    }

    /// The first row the person can act on: the newest commit git replays.
    pub fn first_editable(&self, state: &State) -> Option<gtk::ListBoxRow> {
        let hash = self.order.iter().find(|hash| state.plan.actions.contains_key(*hash))?;
        self.views.get(hash).map(|view| view.row.clone())
    }

    /// The rows in the order they are shown, with their hashes.
    pub fn rows(&self) -> Vec<(String, gtk::ListBoxRow)> {
        self.order.iter().filter_map(|hash| self.views.get(hash).map(|view| (hash.clone(), view.row.clone()))).collect()
    }
}

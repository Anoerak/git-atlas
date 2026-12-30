//! The frame of the dialogs that change a pull request: Cancel and the verb in the title bar, the fields of the caller, and a line
//! for what GitHub refused. The dialog stays open while the change is on its way and when it fails, so that what was typed is not lost.

use crate::i18n::tr;
use adw::prelude::*;
use gtk::glib;

#[derive(Clone)]
pub struct Form {
    dialog: adw::Dialog,
    go: gtk::Button,
    cancel: gtk::Button,
    error: gtk::Label,
    fields: gtk::Box,
    body: gtk::Box,
}

impl Form {
    pub fn new(title: &str, verb: &str, destructive: bool, width: i32) -> Self {
        let go = gtk::Button::builder()
            .label(tr(verb))
            .css_classes([if destructive { "destructive-action" } else { "suggested-action" }])
            .build();
        let cancel = gtk::Button::with_label(&tr("Cancel"));
        let header = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
        header.pack_start(&cancel);
        header.pack_end(&go);
        let error = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .selectable(true)
            .visible(false)
            .css_classes(["tone-failing", "convo-error"])
            .build();
        let body = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(14)
            .margin_end(14)
            .build();
        let fields = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).vexpand(true).build();
        body.append(&fields);
        body.append(&error);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&body));
        let dialog = adw::Dialog::builder()
            .title(tr(title))
            .content_width(width)
            .follows_content_size(false)
            .child(&view)
            .build();
        let closing = dialog.clone();
        cancel.connect_clicked(move |_| {
            closing.close();
        });
        // The button is in the title bar, out of the way of a keyboard: Ctrl+Return presses it from any field.
        let keys = gtk::ShortcutController::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let pressed = go.clone();
        let action = gtk::CallbackAction::new(move |_, _| {
            if pressed.is_sensitive() {
                pressed.emit_clicked();
            }
            glib::Propagation::Stop
        });
        keys.add_shortcut(gtk::Shortcut::new(gtk::ShortcutTrigger::parse_string("<Primary>Return"), Some(action)));
        view.add_controller(keys);
        Self { dialog, go, cancel, error, fields, body }
    }

    /// Whether the main button can be pressed: a dialog that shows a plan switches it off when the plan cannot be carried out.
    pub fn allow(&self, yes: bool) {
        self.go.set_sensitive(yes);
    }

    /// The main button says what pressing it does, which a dialog that reads a plan can only know once the plan is in.
    pub fn set_verb(&self, text: &str) {
        self.go.set_label(text);
    }

    /// What the pointer says over the main button, for a button that is off.
    pub fn set_hint(&self, text: Option<&str>) {
        self.go.set_tooltip_text(text);
    }

    /// A dialog that holds a long list is taller than its content asks for.
    pub fn tall(&self, height: i32) {
        self.dialog.set_content_height(height);
    }

    /// Called once the dialog has closed, by Cancel, Escape or the main button.
    pub fn on_closed(&self, closed: impl Fn() + 'static) {
        self.dialog.connect_closed(move |_| closed());
    }

    /// For a dialog that only shows something: its Cancel says Close.
    pub fn set_cancel_label(&self, label: &str) {
        self.cancel.set_label(&tr(label));
    }

    /// A field above the line that shows a refusal.
    pub fn add(&self, field: &impl IsA<gtk::Widget>) {
        self.fields.append(field);
    }

    pub fn on_accept(&self, accept: impl Fn(&Form) + 'static) {
        let form = self.clone();
        self.go.connect_clicked(move |_| accept(&form));
    }

    /// While the change is on its way nothing can be typed or pressed.
    /// The fields and the button are usable again, with no error shown.
    pub fn idle(&self) {
        self.error.set_visible(false);
        self.body.set_sensitive(true);
        self.go.set_sensitive(true);
    }

    pub fn busy(&self) {
        self.error.set_visible(false);
        self.body.set_sensitive(false);
        self.go.set_sensitive(false);
    }

    /// Closes on success; on a refusal shows GitHub's sentence and gives the fields back.
    pub fn finish(&self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.dialog.close();
            }
            Err(text) => self.fail(&text),
        }
    }

    pub fn fail(&self, text: &str) {
        self.error.set_text(&tr(text));
        self.error.set_visible(true);
        self.body.set_sensitive(true);
        self.go.set_sensitive(true);
    }

    /// The focus starts in the first field, not on Cancel in the title bar, so typing and Space reach the field.
    pub fn present(&self, anchor: &impl IsA<gtk::Widget>) {
        self.present_focused(anchor, None);
    }

    /// The same, with the focus on `focus` when the caller knows better than the first field.
    pub fn present_focused(&self, anchor: &impl IsA<gtk::Widget>, focus: Option<&gtk::Widget>) {
        if let Some(widget) = focus.cloned().or_else(|| first_field(self.fields.upcast_ref())) {
            self.dialog.set_focus(Some(&widget));
        }
        self.dialog.present(Some(anchor));
    }
}

/// A box for several lines of text, with its buffer.
/// The first thing in a field area that takes typing or a press: scrolled windows and labels take the focus too, but nothing is typed into them.
fn first_field(widget: &gtk::Widget) -> Option<gtk::Widget> {
    let plain = widget.is::<gtk::ScrolledWindow>() || widget.is::<gtk::Viewport>() || widget.is::<gtk::Label>();
    if !plain && widget.is_focusable() && widget.is_sensitive() {
        return Some(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(next) = child {
        if let Some(found) = first_field(&next) {
            return Some(found);
        }
        child = next.next_sibling();
    }
    None
}

pub fn text_area(initial: &str, height: i32, monospace: bool) -> (gtk::ScrolledWindow, gtk::TextBuffer) {
    let view = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .top_margin(6)
        .bottom_margin(6)
        .left_margin(8)
        .right_margin(8)
        .monospace(monospace)
        .build();
    view.buffer().set_text(initial);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&view)
        .min_content_height(height)
        .hexpand(true)
        .vexpand(true)
        .has_frame(true)
        .build();
    (scroll.clone(), view.buffer())
}

pub fn text_of(buffer: &gtk::TextBuffer) -> String {
    buffer.text(&buffer.start_iter(), &buffer.end_iter(), false).to_string()
}

pub fn caption(text: &str) -> gtk::Label {
    gtk::Label::builder().label(tr(text)).xalign(0.0).css_classes(["convo-dim"]).build()
}

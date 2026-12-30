//! The bar under the Changes list: the message, what it commits to, Amend and the Commit button. While a merge, rebase, cherry-pick
//! or revert is stopped, a note takes the place of the message and the button.

mod notes;
mod operation;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use atlas_core::commit::short_hash;
use atlas_core::status::ParsedStatus;
use gtk::gdk;
use notes::FailureNote;
use operation::OperationPanel;

use crate::graph::MAX_WIDTH;
use crate::i18n::{n_, tr, tr_f};

type OnCommit = Rc<RefCell<Option<Box<dyn Fn(String, bool)>>>>;
type OnAmend = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;
type OnWrite = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;

#[derive(Clone)]
pub struct CommitBox(Rc<Inner>);

struct Inner {
    widget: gtk::Box,
    form: gtk::Stack,
    buffer: gtk::TextBuffer,
    placeholder: gtk::Label,
    context: gtk::Label,
    amend: gtk::CheckButton,
    running: gtk::Box,
    running_label: gtk::Label,
    submit: gtk::Button,
    write: gtk::Button,
    writing: Cell<bool>,
    operation: OperationPanel,
    failure: FailureNote,
    staged: Cell<usize>,
    // The files in conflict as of the last status: a refusal to continue is out of date once they change.
    conflicts: Cell<usize>,
    busy: Cell<bool>,
    // While the box changes the Amend check itself, its handler stays quiet.
    silent: Cell<bool>,
    on_commit: OnCommit,
    on_amend: OnAmend,
    on_write: OnWrite,
}

fn field() -> (gtk::Overlay, gtk::TextView, gtk::Label) {
    let view = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .top_margin(6)
        .bottom_margin(6)
        .left_margin(8)
        .right_margin(8)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(54)
        .max_content_height(54)
        .child(&view)
        .build();
    scroller.add_css_class("commit-message");
    let placeholder = gtk::Label::builder()
        .label(tr("Message (Ctrl+Enter to commit)"))
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .margin_start(8)
        .margin_top(6)
        .build();
    placeholder.add_css_class("commit-placeholder");
    placeholder.set_can_target(false);
    let overlay = gtk::Overlay::builder().child(&scroller).build();
    overlay.add_overlay(&placeholder);
    (overlay, view, placeholder)
}

impl CommitBox {
    pub fn new() -> Self {
        let (overlay, view, placeholder) = field();
        let context = gtk::Label::builder().xalign(0.0).css_classes(["commit-context"]).build();
        let amend = gtk::CheckButton::builder().label(tr("Amend previous commit")).build();
        let left = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(4)
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        left.append(&context);
        left.append(&amend);
        let spinner = gtk::Spinner::builder().spinning(true).build();
        let running_label = gtk::Label::builder().css_classes(["dim-label"]).build();
        let running = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).visible(false).build();
        running.append(&spinner);
        running.append(&running_label);
        let submit = gtk::Button::builder()
            .label(tr("Commit"))
            .valign(gtk::Align::Center)
            .css_classes(["suggested-action"])
            .build();
        let write = gtk::Button::builder()
            .child(&adw::ButtonContent::builder().label(tr("Write")).icon_name("document-edit-symbolic").build())
            .valign(gtk::Align::Center)
            .build();
        let footer = gtk::Box::builder().spacing(12).build();
        footer.append(&left);
        footer.append(&running);
        footer.append(&write);
        footer.append(&submit);
        let message = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).build();
        message.append(&overlay);
        message.append(&footer);

        let (operation, failure) = (OperationPanel::new(), FailureNote::new());
        let form = gtk::Stack::builder().hhomogeneous(true).vhomogeneous(false).build();
        form.add_named(&message, Some("message"));
        form.add_named(operation.widget(), Some("operation"));
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(10)
            .margin_top(10)
            .margin_bottom(10)
            .margin_start(12)
            .margin_end(12)
            .build();
        content.append(&form);
        content.append(failure.widget());
        let clamp = adw::Clamp::builder()
            .unit(adw::LengthUnit::Px)
            .maximum_size(MAX_WIDTH)
            .tightening_threshold(MAX_WIDTH)
            .child(&content)
            .build();
        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        widget.add_css_class("commit-box");
        widget.append(&clamp);

        let this = CommitBox(Rc::new(Inner {
            widget,
            form,
            buffer: view.buffer(),
            placeholder,
            context,
            amend,
            running,
            running_label,
            submit,
            write,
            writing: Cell::new(false),
            operation,
            failure,
            staged: Cell::new(0),
            conflicts: Cell::new(0),
            busy: Cell::new(false),
            silent: Cell::new(false),
            on_commit: Rc::default(),
            on_amend: Rc::default(),
            on_write: Rc::default(),
        }));
        this.wire(&view);
        this.refresh();
        this
    }

    fn wire(&self, view: &gtk::TextView) {
        let inner = &self.0;
        inner.buffer.connect_changed({
            let this = self.clone();
            move |_| this.refresh()
        });
        inner.submit.connect_clicked({
            let this = self.clone();
            move |_| this.submit()
        });
        inner.write.connect_clicked({
            let this = self.clone();
            move |_| {
                if let Some(f) = this.0.on_write.borrow().as_ref() {
                    f(this.amending());
                }
            }
        });
        // The button is there while the assistant is on in the settings.
        crate::settings::shared().bind_property("assist-enabled", &inner.write, "visible").sync_create().build();
        inner.amend.connect_toggled({
            let this = self.clone();
            move |check| {
                this.refresh();
                if this.0.silent.get() {
                    return;
                }
                if let Some(f) = this.0.on_amend.borrow().as_ref() {
                    f(check.is_active());
                }
            }
        });
        // Ctrl+Enter commits from inside the field; the field would otherwise take Enter for a new line.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed({
            let this = self.clone();
            move |_, key, _, state| {
                let enter = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter);
                if enter && state.contains(gdk::ModifierType::CONTROL_MASK) {
                    this.submit();
                    return gtk::glib::Propagation::Stop;
                }
                gtk::glib::Propagation::Proceed
            }
        });
        view.add_controller(keys);
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    /// Called with the message and whether to amend, when the person commits.
    pub fn connect_commit(&self, f: impl Fn(String, bool) + 'static) {
        *self.0.on_commit.borrow_mut() = Some(Box::new(f));
    }

    /// Called when Amend is ticked or cleared by the person.
    pub fn connect_continue(&self, f: impl Fn(atlas_core::operation::OperationKind) + 'static) {
        self.0.operation.connect_continue(f);
    }

    pub fn connect_abort(&self, f: impl Fn(atlas_core::operation::OperationKind) + 'static) {
        self.0.operation.connect_abort(f);
    }

    /// Called with whether Amend is ticked, when the person asks the assistant for a message.
    pub fn connect_write(&self, f: impl Fn(bool) + 'static) {
        *self.0.on_write.borrow_mut() = Some(Box::new(f));
    }

    /// The assistant is writing: the button and the commit are off meanwhile, and the bar says so.
    pub fn set_writing(&self, on: bool) {
        self.0.writing.set(on);
        self.set_running(on.then_some(n_("Writing the message")));
    }

    /// As the Write button: nothing happens when it is hidden or cannot be used now.
    pub fn write(&self) {
        let button = &self.0.write;
        if button.is_visible() && button.is_sensitive() {
            button.emit_clicked();
        }
    }

    pub fn writing(&self) -> bool {
        self.0.writing.get()
    }

    pub fn connect_amend(&self, f: impl Fn(bool) + 'static) {
        *self.0.on_amend.borrow_mut() = Some(Box::new(f));
    }

    pub fn message(&self) -> String {
        let buffer = &self.0.buffer;
        buffer.text(&buffer.start_iter(), &buffer.end_iter(), false).to_string()
    }

    pub fn set_message(&self, text: &str) {
        self.0.buffer.set_text(text);
    }

    pub fn amending(&self) -> bool {
        self.0.amend.is_active()
    }

    /// The staged files, the branch and HEAD as the status says now.
    pub fn set_status(&self, status: &ParsedStatus) {
        let inner = &self.0;
        inner.staged.set(status.staged.len());
        inner.context.set_label(&tr_f!(
            "Committing to {branch}",
            branch = status.branch.clone().unwrap_or_else(|| tr("a detached HEAD"))
        ));
        match &status.head_hash {
            Some(head) => {
                inner.amend.set_label(Some(&tr_f!("Amend previous commit ({hash})", hash = short_hash(head))))
            }
            None => self.set_amend_quietly(false),
        }
        inner.amend.set_visible(status.head_hash.is_some());
        if inner.conflicts.replace(status.conflicted.len()) != status.conflicted.len() {
            inner.failure.clear();
        }
        match status.operation {
            Some(kind) => {
                inner.operation.set(kind, status);
                inner.form.set_visible_child_name("operation");
            }
            None => inner.form.set_visible_child_name("message"),
        }
        self.refresh();
    }

    fn set_amend_quietly(&self, on: bool) {
        self.0.silent.set(true);
        self.0.amend.set_active(on);
        self.0.silent.set(false);
    }

    /// What is being done ("Committing"), or nothing: the buttons are off meanwhile.
    pub fn set_running(&self, what: Option<&str>) {
        let inner = &self.0;
        inner.busy.set(what.is_some());
        inner.operation.set_busy(what.is_some());
        inner.running.set_visible(what.is_some());
        inner.running_label.set_label(&what.map(|text| format!("{}\u{2026}", tr(text))).unwrap_or_default());
        self.refresh();
    }

    pub fn set_failure(&self, failure: Option<(&str, Option<&str>)>) {
        match failure {
            Some((message, output)) => self.0.failure.show(message, output),
            None => self.0.failure.clear(),
        }
    }

    /// The commit was made: the field empties unless more was typed meanwhile, and Amend is cleared.
    pub fn committed(&self, text: &str) {
        if self.message().trim() == text.trim() {
            self.set_message("");
        }
        self.0.amend.set_active(false);
    }

    fn can_commit(&self) -> bool {
        let inner = &self.0;
        let blank = self.message().trim().is_empty();
        !inner.busy.get() && (self.amending() || (inner.staged.get() > 0 && !blank))
    }

    fn refresh(&self) {
        let inner = &self.0;
        let amending = self.amending();
        let staged = inner.staged.get();
        inner.submit.set_label(&if amending {
            tr("Amend commit").to_string()
        } else if staged > 0 {
            tr_f!("Commit {staged} staged", staged = staged)
        } else {
            tr("Commit").to_string()
        });
        inner.submit.set_sensitive(self.can_commit());
        inner.submit.set_tooltip_text(Some(&tr(if amending || (staged > 0 && !self.message().trim().is_empty()) {
            n_("Commit (Ctrl+Enter)")
        } else if staged == 0 {
            n_("Stage some changes first")
        } else {
            n_("Enter a commit message")
        })));
        let can_write = !inner.busy.get() && !inner.writing.get() && (staged > 0 || amending);
        inner.write.set_sensitive(can_write);
        inner.write.set_tooltip_text(Some(&tr(if inner.writing.get() {
            n_("The assistant is writing the message")
        } else if staged == 0 && !amending {
            n_("Stage some changes first")
        } else {
            n_("Write the commit message with the assistant")
        })));
        inner.amend.set_sensitive(!inner.busy.get());
        inner.placeholder.set_visible(inner.buffer.char_count() == 0);
    }

    fn submit(&self) {
        if !self.can_commit() {
            return;
        }
        if let Some(f) = self.0.on_commit.borrow().as_ref() {
            f(self.message(), self.amending());
        }
    }
}

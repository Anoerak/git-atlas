//! What takes the place of the message while a merge, rebase, cherry-pick or revert is stopped: where it stopped, one segment for each
//! step of a rebase, the files in conflict, and the two ways out. Continue waits for the files to be resolved; Abort asks first.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use atlas_core::commit::short_hash;
use atlas_core::operation::OperationKind;
use atlas_core::operation_actions::operation_words;
use atlas_core::status::ParsedStatus;
use gtk::prelude::*;

use super::notes::{operation_detail, operation_title};
use crate::i18n::{tr, tr_f};

type OnKind = Rc<RefCell<Option<Box<dyn Fn(OperationKind)>>>>;

const SHOWN_FILES: usize = 5;
/// More steps than this make segments too thin to tell apart; the bar is left out and the text says how far it is.
const MAX_SEGMENTS: u32 = 150;

/// The class of each segment: the steps done, the one git stopped at (stuck while files are in conflict), and those to come.
pub fn step_classes(step: u32, total: u32, conflicted: usize) -> Vec<&'static str> {
    let current = step.saturating_sub(1);
    (0..total)
        .map(|at| match at.cmp(&current) {
            std::cmp::Ordering::Less => "step-done",
            std::cmp::Ordering::Equal if conflicted > 0 => "step-stuck",
            std::cmp::Ordering::Equal => "step-now",
            std::cmp::Ordering::Greater => "step-todo",
        })
        .collect()
}

#[derive(Clone)]
pub struct OperationPanel(Rc<Inner>);

struct Inner {
    widget: gtk::Box,
    title: gtk::Label,
    steps: gtk::Box,
    stopped: gtk::Box,
    detail: gtk::Label,
    files: gtk::Box,
    proceed: gtk::Button,
    abort: gtk::Button,
    kind: Cell<Option<OperationKind>>,
    conflicted: Cell<usize>,
    busy: Cell<bool>,
    on_continue: OnKind,
    on_abort: OnKind,
}

fn text(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder().xalign(0.0).wrap(true).css_classes(classes.to_vec()).build()
}

fn file_row(path: &str) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).css_classes(["op-file"]).build();
    row.append(&gtk::Label::builder().label("U").css_classes(["op-file-badge"]).build());
    let (dir, name) = path.rsplit_once('/').map_or(("", path), |(dir, name)| (dir, name));
    row.append(&gtk::Label::builder().label(name).css_classes(["op-file-name"]).build());
    if !dir.is_empty() {
        row.append(
            &gtk::Label::builder()
                .label(dir)
                .ellipsize(gtk::pango::EllipsizeMode::Start)
                .css_classes(["dim-label"])
                .build(),
        );
    }
    row.append(
        &gtk::Label::builder()
            .label(tr("in conflict"))
            .hexpand(true)
            .halign(gtk::Align::End)
            .css_classes(["dim-label"])
            .build(),
    );
    row.set_tooltip_text(Some(path));
    row
}

impl OperationPanel {
    pub fn new() -> Self {
        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
        let title = text(&["operation-title"]);
        let steps = gtk::Box::builder().spacing(4).homogeneous(true).visible(false).css_classes(["op-steps"]).build();
        let stopped = gtk::Box::builder().spacing(6).visible(false).build();
        let detail = text(&["dim-label"]);
        let files = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let proceed = gtk::Button::builder().label(tr("Continue")).build();
        let abort = gtk::Button::builder().css_classes(["destructive-action"]).build();
        let buttons = gtk::Box::builder().spacing(8).halign(gtk::Align::End).build();
        buttons.append(&proceed);
        buttons.append(&abort);
        for part in [
            title.upcast_ref::<gtk::Widget>(),
            steps.upcast_ref(),
            stopped.upcast_ref(),
            detail.upcast_ref(),
            files.upcast_ref(),
            buttons.upcast_ref(),
        ] {
            widget.append(part);
        }
        let this = OperationPanel(Rc::new(Inner {
            widget,
            title,
            steps,
            stopped,
            detail,
            files,
            proceed,
            abort,
            kind: Cell::new(None),
            conflicted: Cell::new(0),
            busy: Cell::new(false),
            on_continue: Rc::default(),
            on_abort: Rc::default(),
        }));
        let (again, other) = (this.clone(), this.clone());
        this.0.proceed.connect_clicked(move |_| again.emit(&again.0.on_continue));
        this.0.abort.connect_clicked(move |_| other.emit(&other.0.on_abort));
        this
    }

    fn emit(&self, handler: &OnKind) {
        if let (Some(kind), Some(f)) = (self.0.kind.get(), handler.borrow().as_ref()) {
            f(kind);
        }
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.0.widget.upcast_ref()
    }

    pub fn connect_continue(&self, f: impl Fn(OperationKind) + 'static) {
        self.0.on_continue.replace(Some(Box::new(f)));
    }

    pub fn connect_abort(&self, f: impl Fn(OperationKind) + 'static) {
        self.0.on_abort.replace(Some(Box::new(f)));
    }

    /// The buttons are off while an action runs.
    pub fn set_busy(&self, busy: bool) {
        self.0.busy.set(busy);
        self.refresh();
    }

    fn refresh(&self) {
        let inner = &self.0;
        let waiting = inner.conflicted.get() > 0;
        inner.proceed.set_sensitive(!waiting && !inner.busy.get());
        inner.abort.set_sensitive(!inner.busy.get());
        let words = inner.kind.get().map(operation_words);
        let proceed = if waiting {
            Some(tr("Resolve the files in conflict first"))
        } else {
            words.as_ref().map(|words| tr(words.proceed))
        };
        inner.proceed.set_tooltip_text(proceed.as_deref());
        inner.abort.set_tooltip_text(words.map(|words| tr(words.hint)).as_deref());
    }

    pub fn set(&self, kind: OperationKind, status: &ParsedStatus) {
        let inner = &self.0;
        inner.kind.set(Some(kind));
        inner.conflicted.set(status.conflicted.len());
        inner.title.set_label(&operation_title(kind));
        inner.detail.set_label(&operation_detail(status.conflicted.len(), status.rebase.as_ref()));
        inner.abort.set_label(&tr(operation_words(kind).abort));

        clear(&inner.steps);
        let rebase = status.rebase.as_ref().filter(|rebase| rebase.total > 1 && rebase.total <= MAX_SEGMENTS);
        inner.steps.set_visible(rebase.is_some());
        if let Some(rebase) = rebase {
            for class in step_classes(rebase.step, rebase.total, status.conflicted.len()) {
                inner.steps.append(&gtk::Box::builder().hexpand(true).css_classes(["op-step", class]).build());
            }
        }

        clear(&inner.stopped);
        let stopped = status
            .rebase
            .as_ref()
            .and_then(|rebase| rebase.stopped_hash.as_ref().map(|hash| (hash, &rebase.stopped_subject)));
        inner.stopped.set_visible(stopped.is_some());
        if let Some((hash, subject)) = stopped {
            inner.stopped.append(&gtk::Label::builder().label(tr("Stopped at")).css_classes(["dim-label"]).build());
            inner.stopped.append(&gtk::Label::builder().label(short_hash(hash)).css_classes(["monospace"]).build());
            inner.stopped.append(
                &gtk::Label::builder()
                    .label(subject.as_str())
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .css_classes(["dim-label"])
                    .build(),
            );
        }

        clear(&inner.files);
        for file in status.conflicted.iter().take(SHOWN_FILES) {
            inner.files.append(&file_row(&file.path));
        }
        if status.conflicted.len() > SHOWN_FILES {
            inner.files.append(
                &gtk::Label::builder()
                    .label(tr_f!("and {count} more", count = status.conflicted.len() - SHOWN_FILES))
                    .xalign(0.0)
                    .css_classes(["dim-label"])
                    .build(),
            );
        }
        inner.files.set_visible(!status.conflicted.is_empty());
        self.refresh();
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_done_are_green_the_current_one_runs_and_the_rest_wait() {
        assert_eq!(step_classes(3, 5, 0), ["step-done", "step-done", "step-now", "step-todo", "step-todo"]);
    }

    #[test]
    fn the_current_step_is_stuck_while_files_are_in_conflict() {
        assert_eq!(step_classes(2, 4, 2), ["step-done", "step-stuck", "step-todo", "step-todo"]);
    }

    #[test]
    fn a_step_counter_that_is_zero_or_past_the_end_does_not_panic() {
        assert_eq!(step_classes(0, 3, 0), ["step-now", "step-todo", "step-todo"]);
        assert_eq!(step_classes(9, 3, 1), ["step-done", "step-done", "step-done"]);
        assert!(step_classes(1, 0, 0).is_empty());
    }
}

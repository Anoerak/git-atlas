//! The texts for a stopped operation, and the note that says why an action failed.

use crate::i18n::{tr, tr_f, tr_nf};
use atlas_core::operation::OperationKind;
use atlas_core::operation_actions::operation_words;
use atlas_core::rebase_progress::RebaseProgress;
use gtk::prelude::*;

pub fn operation_title(kind: OperationKind) -> String {
    tr(operation_words(kind).title)
}

fn files(count: usize) -> String {
    tr_nf!("{count} file", "{count} files", count)
}

pub fn operation_detail(conflicted: usize, rebase: Option<&RebaseProgress>) -> String {
    let mut text = if conflicted == 0 {
        tr("No file is in conflict.").to_string()
    } else {
        tr_f!("{files} in conflict. Resolve them in your editor, then stage them.", files = files(conflicted))
    };
    if let Some(rebase) = rebase.filter(|rebase| rebase.total > 0) {
        text = tr_f!(
            "Step {step} of {total}, onto {onto}. {text}",
            step = rebase.step,
            total = rebase.total,
            onto = rebase.onto,
            text = text
        );
    }
    text
}

fn label(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder().xalign(0.0).wrap(true).selectable(true).css_classes(classes.to_vec()).build()
}

pub struct FailureNote {
    widget: gtk::Box,
    message: gtk::Label,
    output: gtk::Label,
    scroller: gtk::ScrolledWindow,
}

impl FailureNote {
    pub fn new() -> Self {
        let widget = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).visible(false).build();
        let message = label(&["failure-text"]);
        let output = label(&["failure-output", "monospace"]);
        output.set_wrap(false);
        let scroller = gtk::ScrolledWindow::builder()
            .max_content_height(96)
            .propagate_natural_height(true)
            .child(&output)
            .visible(false)
            .build();
        scroller.add_css_class("failure-box");
        widget.append(&message);
        widget.append(&scroller);
        Self { widget, message, output, scroller }
    }

    pub fn widget(&self) -> &gtk::Widget {
        self.widget.upcast_ref()
    }

    /// The one line, and what git or a hook printed when that is more than the line.
    pub fn show(&self, message: &str, output: Option<&str>) {
        self.message.set_label(message);
        self.output.set_label(output.unwrap_or(""));
        self.scroller.set_visible(output.is_some());
        self.widget.set_visible(true);
    }

    pub fn clear(&self) {
        self.widget.set_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::rebase_progress::RebaseReason;

    fn rebase(step: u32, total: u32) -> RebaseProgress {
        RebaseProgress {
            step,
            total,
            branch: None,
            onto: "main".into(),
            stopped_hash: None,
            stopped_subject: String::new(),
            reason: RebaseReason::Conflict,
            autostash: false,
        }
    }

    #[test]
    fn the_title_names_the_operation() {
        assert_eq!(operation_title(OperationKind::Merge), "A merge is in progress");
        assert_eq!(operation_title(OperationKind::CherryPick), "A cherry-pick is in progress");
    }

    #[test]
    fn the_detail_counts_the_files_in_conflict() {
        assert_eq!(operation_detail(0, None), "No file is in conflict.");
        assert_eq!(operation_detail(1, None), "1 file in conflict. Resolve them in your editor, then stage them.");
        assert_eq!(operation_detail(3, None), "3 files in conflict. Resolve them in your editor, then stage them.");
    }

    #[test]
    fn a_rebase_says_how_far_it_has_come_unless_it_does_not_know() {
        assert_eq!(
            operation_detail(1, Some(&rebase(2, 5))),
            "Step 2 of 5, onto main. 1 file in conflict. Resolve them in your editor, then stage them."
        );
        assert_eq!(operation_detail(0, Some(&rebase(0, 0))), "No file is in conflict.");
    }
}

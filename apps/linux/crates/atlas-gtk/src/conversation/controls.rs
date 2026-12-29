//! The buttons the page gains once it is known what the person may do: a row under the header, the merge buttons in the box at the
//! end, and the reply and resolve buttons of a thread. A button that GitHub would refuse is not drawn.

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_conversation::{PullConversation, ReviewThread};
use atlas_github::pull_write::{reply_in_thread, resolve_thread, set_auto_merge, set_draft};
use gtk::prelude::*;

use super::form::{Form, text_area, text_of};
use super::writes::Writes;
use super::{
    assignees_dialog, edit_dialog, labels_dialog, merge_dialog, milestone_dialog, projects_dialog, reviewers_dialog,
};
use crate::i18n::{n_, tr, tr_f};

fn flat(label: &str, tip: &str) -> gtk::Button {
    gtk::Button::builder().label(tr(label)).tooltip_text(tr(tip)).css_classes(["flat", "convo-action"]).build()
}

/// Edit, labels, reviewers, and draft or ready, under the title.
pub fn action_row(writes: &Writes, conversation: &PullConversation, actions: &PullActions) -> Option<gtk::Widget> {
    let row = gtk::Box::builder().spacing(2).css_classes(["convo-actions"]).build();
    if actions.can_update {
        let edit = flat(n_("Edit"), n_("Change the title and the description"));
        let (writes_in, actions_in) = (writes.clone(), actions.clone());
        edit.connect_clicked(move |_| edit_dialog::open(&writes_in, &actions_in));
        row.append(&edit);
    }
    if actions.can_edit_labels() {
        let labels = flat(n_("Labels"), n_("Add or take off labels"));
        let (writes_in, actions_in, current) = (writes.clone(), actions.clone(), conversation.labels.clone());
        labels.connect_clicked(move |_| labels_dialog::open(&writes_in, &current, &actions_in));
        row.append(&labels);
    }
    if actions.can_triage() {
        let assignees = flat(n_("Assignees"), n_("Assign or unassign people"));
        let (writes_in, actions_in) = (writes.clone(), actions.clone());
        assignees.connect_clicked(move |_| assignees_dialog::open(&writes_in, &actions_in));
        row.append(&assignees);
        let milestone = flat(n_("Milestone"), n_("Set or clear the milestone"));
        let (writes_in, actions_in) = (writes.clone(), actions.clone());
        milestone.connect_clicked(move |_| milestone_dialog::open(&writes_in, &actions_in));
        row.append(&milestone);
        let projects = flat(n_("Projects"), n_("Add it to a project, or take it out of one"));
        let writes_in = writes.clone();
        projects.connect_clicked(move |_| projects_dialog::open(&writes_in));
        row.append(&projects);
    }
    if actions.is_open() && actions.permission.can_write() {
        let reviewers = flat(n_("Reviewers"), n_("Ask someone to review, or take a request back"));
        let (writes_in, actions_in) = (writes.clone(), actions.clone());
        reviewers.connect_clicked(move |_| reviewers_dialog::open(&writes_in, &actions_in));
        row.append(&reviewers);
    }
    if actions.is_open() && actions.can_update {
        let draft = actions.is_draft;
        let toggle = flat(
            if draft { n_("Ready for review") } else { n_("Convert to draft") },
            if draft { n_("Take the draft mark off") } else { n_("Mark it as not ready") },
        );
        let (writes_in, node) = (writes.clone(), actions.node_id.clone());
        toggle.connect_clicked(move |_| {
            let node = node.clone();
            writes_in.run(
                if draft { n_("Marking it ready") } else { n_("Converting it to a draft") },
                move |client, _, _| set_draft(client, &node, !draft),
                |_| {},
            );
        });
        row.append(&toggle);
    }
    row.first_child().map(|_| row.upcast())
}

/// The merge buttons, or what stops them, for the box at the end of the page.
pub fn merge_controls(writes: &Writes, conversation: &PullConversation, actions: &PullActions) -> Option<gtk::Widget> {
    if !actions.is_open() {
        return None;
    }
    let row = gtk::Box::builder().spacing(8).css_classes(["convo-merge-actions"]).build();
    if let Some(method) = actions.auto_merge {
        row.append(
            &gtk::Label::builder()
                .label(tr_f!("Auto-merge is on: {method}", method = method.label()))
                .xalign(0.0)
                .css_classes(["convo-dim"])
                .build(),
        );
        if actions.can_disable_auto_merge {
            let off = gtk::Button::with_label(&tr("Turn off auto-merge"));
            let (writes_in, node) = (writes.clone(), actions.node_id.clone());
            off.connect_clicked(move |_| {
                let node = node.clone();
                writes_in.run(
                    n_("Turning off auto-merge"),
                    move |client, _, _| set_auto_merge(client, &node, None),
                    |_| {},
                );
            });
            row.append(&off);
        }
    }
    if actions.can_merge() {
        let status = conversation.merge_status.as_str();
        let (conflicts, blocked) = (status == "DIRTY", status == "BLOCKED");
        let without_waiting = blocked && actions.can_merge_as_admin;
        let merge = gtk::Button::builder()
            .label(if without_waiting { tr("Merge without waiting…") } else { tr("Merge pull request…") })
            .css_classes([if without_waiting { "destructive-action" } else { "suggested-action" }])
            .build();
        if conflicts {
            merge.set_sensitive(false);
            merge.set_tooltip_text(Some(&tr("The branch has conflicts: resolve them first.")));
        } else if blocked && !without_waiting {
            merge.set_sensitive(false);
            merge.set_tooltip_text(Some(&tr_f!(
                "{service} says the required checks or reviews are not met.",
                service = atlas_github::hosts::service()
            )));
        }
        let (writes_in, conversation_in, actions_in) = (writes.clone(), conversation.clone(), actions.clone());
        merge.connect_clicked(move |_| {
            merge_dialog::open(&writes_in, &conversation_in, &actions_in, false, without_waiting)
        });
        row.append(&merge);
        if actions.auto_merge.is_none() && actions.can_enable_auto_merge && status != "CLEAN" {
            let auto = gtk::Button::with_label(&tr("Auto-merge…"));
            auto.set_tooltip_text(Some(&tr("Merge by itself once the checks and reviews allow it")));
            let (writes_in, conversation_in, actions_in) = (writes.clone(), conversation.clone(), actions.clone());
            auto.connect_clicked(move |_| merge_dialog::open(&writes_in, &conversation_in, &actions_in, true, false));
            row.append(&auto);
        }
    }
    row.first_child().map(|_| row.upcast())
}

/// Reply, and resolve or reopen, at the foot of a review thread.
pub fn thread_controls(writes: &Writes, thread: &ReviewThread, actions: &PullActions) -> gtk::Widget {
    let row = gtk::Box::builder().spacing(2).css_classes(["convo-thread-actions"]).build();
    let reply = flat(n_("Reply…"), n_("Answer in this thread"));
    let (writes_in, id) = (writes.clone(), thread.id.clone());
    reply.connect_clicked(move |_| {
        let form = Form::new(n_("Reply"), n_("Reply"), false, 520);
        let (area, buffer) = text_area("", 130, false);
        form.add(&area);
        let (writes, id) = (writes_in.clone(), id.clone());
        form.on_accept(move |form| {
            let text = text_of(&buffer);
            form.busy();
            let (form, id) = (form.clone(), id.clone());
            writes.run(
                n_("Sending the reply"),
                move |client, _, _| reply_in_thread(client, &id, &text),
                move |result| form.finish(result),
            );
        });
        form.present(writes_in.anchor());
    });
    row.append(&reply);
    if let Some(access) = actions.thread(&thread.id) {
        let resolve = !thread.is_resolved;
        if (resolve && access.can_resolve) || (!resolve && access.can_unresolve) {
            let toggle = flat(if resolve { n_("Resolve conversation") } else { n_("Unresolve conversation") }, "");
            let (writes_in, id) = (writes.clone(), thread.id.clone());
            toggle.connect_clicked(move |_| {
                let id = id.clone();
                writes_in.run(
                    if resolve { n_("Resolving") } else { n_("Reopening the conversation") },
                    move |client, _, _| resolve_thread(client, &id, resolve),
                    |_| {},
                );
            });
            row.append(&toggle);
        }
    }
    row.upcast()
}

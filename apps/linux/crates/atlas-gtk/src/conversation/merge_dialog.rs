//! The question before a merge, or before auto-merge is turned on: how, with what message, into what. Nothing here answers to Return,
//! so a merge is only ever made by pressing its own button.

use std::rc::Rc;

use atlas_github::pull_actions::PullActions;
use atlas_github::pull_conversation::PullConversation;
use atlas_github::pull_write::{MergeMethod, MergeRequest, merge_pull, set_auto_merge};
use gtk::prelude::*;

use super::form::{Form, caption, text_area, text_of};
use super::writes::Writes;
use crate::i18n::{n_, tr, tr_f};

/// What a blank box means: GitHub's own message for the repository, which is not ours to guess.
fn typed(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// `auto` turns on auto-merge instead of merging now. `without_waiting` is a merge GitHub only allows an administrator.
pub fn open(
    writes: &Writes,
    conversation: &PullConversation,
    actions: &PullActions,
    auto: bool,
    without_waiting: bool,
) {
    let verb = if auto {
        n_("Turn on auto-merge")
    } else if without_waiting {
        n_("Merge without waiting")
    } else {
        n_("Merge pull request")
    };
    let form = Form::new(if auto { n_("Auto-merge") } else { n_("Merge pull request") }, verb, without_waiting, 560);
    let what = if auto {
        tr_f!(
            "#{number} into {base} when its checks and reviews allow it",
            number = conversation.number,
            base = conversation.base
        )
    } else {
        tr_f!("#{number} into {base}", number = conversation.number, base = conversation.base)
    };
    form.add(&gtk::Label::builder().label(what).xalign(0.0).wrap(true).css_classes(["convo-who"]).build());
    if without_waiting {
        form.add(
            &gtk::Label::builder()
                .label(tr("The requirements of the branch are not met. As an administrator you may merge anyway."))
                .xalign(0.0)
                .wrap(true)
                .css_classes(["tone-failing"])
                .build(),
        );
    }
    let methods: Vec<MergeMethod> = actions.methods.clone();
    let labels: Vec<String> = methods.iter().map(|method| tr(method.label())).collect();
    let names = gtk::StringList::new(&labels.iter().map(String::as_str).collect::<Vec<_>>());
    let choice = gtk::DropDown::builder().model(&names).selected(0).build();
    form.add(&caption(n_("How")));
    form.add(&choice);
    let title = gtk::Entry::builder()
        .placeholder_text(tr_f!(
            "{service}'s default title for this repository",
            service = atlas_github::hosts::service()
        ))
        .max_length(256)
        .build();
    let (area, buffer) = text_area("", 110, false);
    let message = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).build();
    message.append(&caption(n_("Commit title (optional)")));
    message.append(&title);
    message.append(&caption(n_("Commit message (optional)")));
    message.append(&area);
    form.add(&message);
    let method_of = {
        let methods = methods.clone();
        let choice = choice.clone();
        Rc::new(move || methods.get(choice.selected() as usize).copied().unwrap_or(MergeMethod::Merge))
    };
    // A rebase keeps the commits as they are, so it has no message to write.
    let (shown, current) = (message.clone(), method_of.clone());
    choice.connect_selected_notify(move |_| shown.set_visible(current().has_message()));
    message.set_visible(method_of().has_message());
    let (writes_in, node, head) = (writes.clone(), actions.node_id.clone(), actions.head_oid.clone());
    form.on_accept(move |form| {
        let (method, title, text) = (method_of(), typed(&title.text()), typed(&text_of(&buffer)));
        form.busy();
        let form = form.clone();
        if auto {
            let node = node.clone();
            writes_in.run(
                n_("Turning on auto-merge"),
                move |client, _, _| set_auto_merge(client, &node, Some((method, title, text))),
                move |result| form.finish(result),
            );
        } else {
            let request =
                MergeRequest { method, title, message: text, head: Some(head.clone()).filter(|head| !head.is_empty()) };
            writes_in.run(
                n_("Merging"),
                move |client, repo, number| merge_pull(client, repo, number, &request),
                move |result| form.finish(result),
            );
        }
    });
    form.present(writes.anchor());
}

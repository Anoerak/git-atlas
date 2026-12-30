//! The popover that writes a new message for a commit: a subject and a description, as git shows them.

use std::rc::Rc;

use adw::prelude::*;
use atlas_core::rebase_message::{MessageParts, compose_message, split_message};
use atlas_core::rebase_model::{RebaseCommit, message_of};

use super::state::Edit;
use crate::conversation::form::{text_area, text_of};
use crate::i18n::tr;

/// The button of a row that opens the popover. `current` gives the message the plan holds for a commit now, or its own message when
/// none was written. The popover is made when the button is first pressed.
pub(super) fn button(
    commit: &RebaseCommit,
    current: Rc<dyn Fn(&str) -> String>,
    send: Rc<dyn Fn(Edit)>,
) -> gtk::MenuButton {
    let button = gtk::MenuButton::builder().icon_name("document-edit-symbolic").css_classes(["flat"]).build();
    let commit = commit.clone();
    button.set_create_popup_func(move |button| {
        button.set_popover(Some(&popover(&commit, current.clone(), send.clone())));
    });
    button
}

fn popover(commit: &RebaseCommit, current: Rc<dyn Fn(&str) -> String>, send: Rc<dyn Fn(Edit)>) -> gtk::Popover {
    let subject = gtk::Entry::builder().placeholder_text(tr("Subject")).build();
    let (description, buffer) = text_area("", 110, false);
    let original = gtk::Button::with_label(&tr("Use the original"));
    let save = gtk::Button::builder().label(tr("Save")).css_classes(["suggested-action"]).build();
    let buttons = gtk::Box::builder().spacing(8).build();
    buttons.append(&original);
    buttons.append(&gtk::Box::builder().hexpand(true).build());
    buttons.append(&save);
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .width_request(380)
        .build();
    column.append(&gtk::Label::builder().label(tr("Message")).xalign(0.0).css_classes(["heading"]).build());
    column.append(&subject);
    column.append(&description);
    column.append(&buttons);
    let popover = gtk::Popover::builder().child(&column).build();

    let fill = {
        let (subject, buffer) = (subject.clone(), buffer.clone());
        Rc::new(move |text: &str| {
            let parts = split_message(text);
            subject.set_text(&parts.subject);
            buffer.set_text(&parts.description);
        })
    };
    {
        let (hash, fill) = (commit.hash.clone(), fill.clone());
        popover.connect_show(move |_| fill(&current(&hash)));
    }
    // Empty or unchanged text takes the edit back.
    let write: Rc<dyn Fn()> = {
        let (commit, popover, send) = (commit.clone(), popover.clone(), send.clone());
        let subject = subject.clone();
        Rc::new(move || {
            let parts = MessageParts { subject: subject.text().to_string(), description: text_of(&buffer) };
            let text = compose_message(&parts, &commit.subject);
            send(Edit::Message(commit.hash.clone(), (text != message_of(&commit)).then_some(text)));
            popover.popdown();
        })
    };
    let saving = write.clone();
    save.connect_clicked(move |_| saving());
    subject.connect_activate(move |_| write());
    let (commit, closing) = (commit.clone(), popover.clone());
    original.connect_clicked(move |_| {
        send(Edit::Message(commit.hash.clone(), None));
        fill(&message_of(&commit));
        closing.popdown();
    });
    popover
}

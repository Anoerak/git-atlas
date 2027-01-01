//! What sits under a comment once it is known what the person may do to it: the reactions on it, a way to add one, and Edit and Delete.

use atlas_github::pull_actions::{PullActions, Reaction};
use atlas_github::pull_write::{CommentKind, ReactionKind, delete_comment, edit_comment, set_reaction};
use gtk::prelude::*;

use super::form::{Form, caption, text_area, text_of};
use super::writes::Writes;
use crate::i18n::{n_, tr, tr_nf};

fn small(label: &str, tip: &str) -> gtk::Button {
    gtk::Button::builder().label(tr(label)).tooltip_text(tr(tip)).css_classes(["flat", "convo-action"]).build()
}

fn react(writes: &Writes, subject: &str, kind: ReactionKind, on: bool) {
    let subject = subject.to_string();
    writes.run(
        if on { n_("Adding the reaction") } else { n_("Taking the reaction back") },
        move |client, _, _| set_reaction(client, &subject, kind, on),
        |_| {},
    );
}

/// The reactions as buttons that give or take back the person's own, and the picker for one not there yet.
fn reactions(writes: &Writes, subject: &str, shown: &[Reaction], can_react: bool) -> gtk::Box {
    let line = gtk::Box::builder().spacing(4).build();
    for reaction in shown {
        let tip = if reaction.mine {
            tr_nf!(
                "{reaction}: you and {count} others. Press to take yours back.",
                "{reaction}: you and {count} others. Press to take yours back.",
                reaction.count - 1,
                reaction = tr(reaction.kind.label())
            )
        } else {
            tr(reaction.kind.label())
        };
        let chip = gtk::Button::builder()
            .label(format!("{} {}", reaction.kind.emoji(), reaction.count))
            .tooltip_text(tip)
            .sensitive(can_react)
            .css_classes(["flat", "convo-reaction"])
            .build();
        if reaction.mine {
            chip.add_css_class("convo-reaction-mine");
        }
        let (writes_in, subject_in, kind, was_mine) =
            (writes.clone(), subject.to_string(), reaction.kind, reaction.mine);
        chip.connect_clicked(move |_| react(&writes_in, &subject_in, kind, !was_mine));
        line.append(&chip);
    }
    if can_react {
        let picker =
            gtk::Box::builder().spacing(2).margin_top(4).margin_bottom(4).margin_start(4).margin_end(4).build();
        let popover = gtk::Popover::builder().child(&picker).build();
        for kind in ReactionKind::ALL {
            let mine = shown.iter().any(|reaction| reaction.kind == kind && reaction.mine);
            let button =
                gtk::Button::builder().label(kind.emoji()).tooltip_text(tr(kind.label())).css_classes(["flat"]).build();
            let (writes_in, subject_in, closing) = (writes.clone(), subject.to_string(), popover.clone());
            button.connect_clicked(move |_| {
                closing.popdown();
                react(&writes_in, &subject_in, kind, !mine);
            });
            picker.append(&button);
        }
        let add = gtk::MenuButton::builder()
            .icon_name("face-smile-symbolic")
            .tooltip_text(tr("Add a reaction"))
            .popover(&popover)
            .css_classes(["flat", "convo-reaction"])
            .build();
        line.append(&add);
    }
    line
}

fn footer_of(inside: gtk::Box, tail: Option<gtk::Box>) -> Option<gtk::Widget> {
    if inside.first_child().is_none() && tail.is_none() {
        return None;
    }
    let footer = gtk::Box::builder().spacing(4).css_classes(["convo-footer"]).build();
    inside.set_hexpand(true);
    footer.append(&inside);
    if let Some(tail) = tail {
        footer.append(&tail);
    }
    Some(footer.upcast())
}

/// Under the description: only the reactions, since Edit of the pull request is in the row under the title.
pub fn pull_footer(writes: &Writes, actions: &PullActions) -> Option<gtk::Widget> {
    footer_of(reactions(writes, &actions.node_id, &actions.reactions, actions.can_react), None)
}

/// Under a comment of the page or a reply in a thread. `None` when nothing is known about it.
pub fn comment_footer(writes: &Writes, actions: &PullActions, id: &str, kind: CommentKind) -> Option<gtk::Widget> {
    let access = actions.comment(id)?;
    let tail = (access.can_update || access.can_delete).then(|| {
        let tail = gtk::Box::builder().spacing(2).build();
        if access.can_update {
            let edit = small(n_("Edit"), n_("Change the comment"));
            let (writes_in, id_in, body) = (writes.clone(), access.id.clone(), access.body.clone());
            edit.connect_clicked(move |_| edit_dialog(&writes_in, &id_in, &body, kind));
            tail.append(&edit);
        }
        if access.can_delete {
            let delete = small(n_("Delete"), n_("Delete the comment"));
            let (writes_in, id_in) = (writes.clone(), access.id.clone());
            delete.connect_clicked(move |_| delete_dialog(&writes_in, &id_in, kind));
            tail.append(&delete);
        }
        tail
    });
    footer_of(reactions(writes, &access.id, &access.reactions, access.can_react), tail)
}

fn edit_dialog(writes: &Writes, id: &str, body: &str, kind: CommentKind) {
    let form = Form::new(n_("Edit comment"), n_("Save"), false, 560);
    let (area, buffer) = text_area(body, 200, true);
    form.add(&caption(n_("Comment (markdown)")));
    form.add(&area);
    let (id, was, writes_in) = (id.to_string(), body.to_string(), writes.clone());
    form.on_accept(move |form| {
        let text = text_of(&buffer);
        if text.trim().is_empty() {
            return form.fail(n_("The comment is empty."));
        }
        if text == was {
            return form.finish(Ok(()));
        }
        form.busy();
        let (form, id) = (form.clone(), id.clone());
        writes_in.run(
            n_("Saving the comment"),
            move |client, _, _| edit_comment(client, &id, kind, &text),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

fn delete_dialog(writes: &Writes, id: &str, kind: CommentKind) {
    let form = Form::new(n_("Delete comment"), n_("Delete"), true, 380);
    form.add(&caption(n_("Delete this comment? It cannot be undone.")));
    let (id, writes_in) = (id.to_string(), writes.clone());
    form.on_accept(move |form| {
        form.busy();
        let (form, id) = (form.clone(), id.clone());
        writes_in.run(
            n_("Deleting the comment"),
            move |client, _, _| delete_comment(client, &id, kind),
            move |result| form.finish(result),
        );
    });
    form.present(writes.anchor());
}

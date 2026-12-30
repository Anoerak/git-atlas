//! The whole page of one conversation: the header, the description, everything after it in the order it happened, and the box at the end.

use atlas_github::conversation_view::{Entry, Rendered, hidden_note, timeline};
use atlas_github::pull_actions::PullActions;
use atlas_github::pull_detail::PullRequestDetail;
use atlas_github::pull_write::CommentKind;
use gtk::prelude::*;

use super::ctx::Ctx;
use super::writes::Writes;
use super::{comment_controls, compose, controls, header, items, merge_box};
use crate::i18n::{n_, tr_f};

/// `actions` is what the person may do, once known: without it the page is read only, but for the comment box.
pub fn build(
    ctx: &Ctx,
    rendered: &Rendered,
    detail: Option<&PullRequestDetail>,
    actions: Option<&PullActions>,
    writes: &Writes,
) -> gtk::Box {
    let conversation = &rendered.conversation;
    let page =
        gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(14).css_classes(["convo-page"]).build();
    page.append(&header::build(conversation, &ctx.web_base));
    if let Some(row) = actions.and_then(|actions| controls::action_row(writes, conversation, actions)) {
        page.append(&row);
    }
    let said = tr_f!("commented {when}", when = ctx.ago(&conversation.created_at));
    let description_footer = actions.and_then(|actions| comment_controls::pull_footer(writes, actions));
    page.append(&items::comment(
        ctx,
        &conversation.author,
        said.trim_end(),
        "",
        &rendered.description,
        n_("No description provided."),
        description_footer,
    ));
    for entry in timeline(conversation) {
        let widget = match entry {
            Entry::Comment(comment) => {
                conversation.comments.iter().position(|known| std::ptr::eq(known, comment)).map(|at| {
                    let footer = actions.and_then(|actions| {
                        comment_controls::comment_footer(writes, actions, &comment.id, CommentKind::Issue)
                    });
                    items::issue_comment(ctx, comment, &rendered.comments[at], footer)
                })
            }
            Entry::Review(review) => conversation
                .reviews
                .iter()
                .position(|known| std::ptr::eq(known, review))
                .map(|at| items::review(ctx, review, &rendered.reviews[at])),
            Entry::Thread(thread) => {
                conversation.threads.iter().position(|known| std::ptr::eq(known, thread)).map(|at| {
                    let under = |id: &str| {
                        actions.and_then(|actions| {
                            comment_controls::comment_footer(writes, actions, id, CommentKind::Review)
                        })
                    };
                    let widget = items::thread(ctx, thread, &rendered.threads[at], &under);
                    if let (Some(actions), Some(frame)) = (actions, widget.downcast_ref::<gtk::Box>()) {
                        frame.append(&controls::thread_controls(writes, thread, actions));
                    }
                    widget
                })
            }
        };
        if let Some(widget) = widget {
            page.append(&widget);
        }
    }
    if let Some(note) = hidden_note(conversation) {
        page.append(&gtk::Label::builder().label(note).xalign(0.0).css_classes(["convo-dim"]).build());
    }
    let merge_buttons = actions.and_then(|actions| controls::merge_controls(writes, conversation, actions));
    if let Some(boxed) = merge_box::build(ctx, conversation, detail, merge_buttons) {
        page.append(&boxed);
    }
    page.append(&compose::build(writes, actions));
    page
}

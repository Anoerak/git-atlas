//! The whole page of one conversation: the header, the description, everything after it in the order it happened, and the box at the end.

use atlas_github::conversation_view::{Entry, Rendered, hidden_note, timeline};
use atlas_github::pull_detail::PullRequestDetail;
use gtk::prelude::*;

use super::ctx::Ctx;
use super::{header, items, merge_box};

pub fn build(ctx: &Ctx, rendered: &Rendered, detail: Option<&PullRequestDetail>) -> gtk::Box {
    let conversation = &rendered.conversation;
    let page = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(14).css_classes(["convo-page"]).build();
    page.append(&header::build(conversation, &ctx.web_base));
    let said = format!("commented {}", ctx.ago(&conversation.created_at));
    page.append(&items::comment(ctx, &conversation.author, said.trim_end(), "", &rendered.description, "No description provided."));
    for entry in timeline(conversation) {
        let widget = match entry {
            Entry::Comment(comment) => conversation.comments.iter().position(|known| std::ptr::eq(known, comment)).map(|at| items::issue_comment(ctx, comment, &rendered.comments[at])),
            Entry::Review(review) => conversation.reviews.iter().position(|known| std::ptr::eq(known, review)).map(|at| items::review(ctx, review, &rendered.reviews[at])),
            Entry::Thread(thread) => conversation.threads.iter().position(|known| std::ptr::eq(known, thread)).map(|at| items::thread(ctx, thread, &rendered.threads[at])),
        };
        if let Some(widget) = widget {
            page.append(&widget);
        }
    }
    if let Some(note) = hidden_note(conversation) {
        page.append(&gtk::Label::builder().label(note).xalign(0.0).css_classes(["convo-dim"]).build());
    }
    if let Some(boxed) = merge_box::build(ctx, conversation, detail) {
        page.append(&boxed);
    }
    page
}

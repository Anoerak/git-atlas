//! The boxes of the page: a comment, a review and a review thread, each with the circle of whoever wrote it.

use atlas_core::person::avatar_color;
use atlas_github::conversation_view::{HunkKind, hunk_lines, review_said, thread_place};
use atlas_github::html_body::Body;
use atlas_github::pull_conversation::{ConversationComment, PullReview, ReviewThread, ReviewVerdict};
use gtk::prelude::*;

use super::body_view::{build, sideways};
use super::ctx::Ctx;
use crate::avatars::Avatar;
use crate::i18n::{n_, tr, tr_f};

fn circle(login: &str, side: i32) -> gtk::Widget {
    let avatar = Avatar::new(side);
    avatar.set(login, "", avatar_color("", login));
    let holder = gtk::Box::builder().valign(gtk::Align::Start).build();
    holder.append(avatar.widget());
    holder.upcast()
}

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).css_classes(classes).build()
}

fn tag(text: &str) -> gtk::Label {
    label(&tr(text), &["convo-tag"])
}

fn line(who: &str, said: &str, tone: &str) -> gtk::Box {
    let head = gtk::Box::builder().spacing(6).css_classes(["convo-head"]).build();
    head.append(&label(who, &["convo-who"]));
    head.append(&label(said, &[tone]));
    head
}

fn row(avatar: gtk::Widget, boxed: &gtk::Box) -> gtk::Widget {
    boxed.set_hexpand(true);
    let row = gtk::Box::builder().spacing(10).build();
    row.append(&avatar);
    row.append(boxed);
    row.upcast()
}

fn frame(extra: &str) -> gtk::Box {
    let boxed = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["convo-box"]).build();
    if !extra.is_empty() {
        boxed.add_css_class(extra);
    }
    boxed
}

/// The description or a comment. `said` is what the head says after the name; `footer` is what sits under the text.
pub fn comment(
    ctx: &Ctx,
    who: &str,
    said: &str,
    association: &str,
    body: &Body,
    empty: &str,
    footer: Option<gtk::Widget>,
) -> gtk::Widget {
    let boxed = frame("");
    let head = line(who, said, "convo-dim");
    if !association.is_empty() {
        head.append(&tag(association));
    }
    boxed.append(&head);
    boxed.append(&build(body, &ctx.web_base, &tr(empty)));
    if let Some(footer) = footer {
        boxed.append(&footer);
    }
    row(circle(who, 28), &boxed)
}

pub fn issue_comment(
    ctx: &Ctx,
    comment_data: &ConversationComment,
    body: &Body,
    footer: Option<gtk::Widget>,
) -> gtk::Widget {
    let said = tr_f!("commented {when}", when = ctx.ago(&comment_data.created_at));
    comment(ctx, &comment_data.author, said.trim_end(), &comment_data.association, body, "", footer)
}

pub fn review(ctx: &Ctx, review: &PullReview, body: &Body) -> gtk::Widget {
    let (extra, tone) = match review.verdict {
        ReviewVerdict::Approved => ("review-approved", "tone-passing"),
        ReviewVerdict::ChangesRequested => ("review-changes", "tone-failing"),
        _ => ("", "convo-dim"),
    };
    let boxed = frame(extra);
    let head = line(&review.author, &tr(review_said(review.verdict)), tone);
    let when = ctx.ago(&review.submitted_at);
    if !when.is_empty() {
        head.append(&label(&when, &["convo-dim"]));
    }
    boxed.append(&head);
    if body.blocks.is_empty() {
        boxed.add_css_class("convo-box-bare");
    } else {
        boxed.append(&build(body, &ctx.web_base, ""));
    }
    row(circle(&review.author, 28), &boxed)
}

fn hunk(text: &str) -> gtk::Widget {
    let lines = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["convo-hunk"]).build();
    for (kind, text) in hunk_lines(text) {
        let class = match kind {
            HunkKind::At => "convo-hunk-at",
            HunkKind::Add => "convo-hunk-add",
            HunkKind::Del => "convo-hunk-del",
            HunkKind::Context => "convo-hunk-context",
        };
        lines.append(&label(if text.is_empty() { " " } else { text }, &["convo-hunk-line", class]));
    }
    sideways(&lines).upcast()
}

/// A review thread: where it is, the lines it is about, and its replies. `footer` gives what sits under a reply, from its id.
pub fn thread(
    ctx: &Ctx,
    thread: &ReviewThread,
    bodies: &[Body],
    footer: &dyn Fn(&str) -> Option<gtk::Widget>,
) -> gtk::Widget {
    let boxed = frame("convo-thread");
    let head = gtk::Box::builder().spacing(6).css_classes(["convo-head"]).build();
    head.append(
        &gtk::Label::builder()
            .label(thread_place(thread))
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Start)
            .css_classes(["convo-path"])
            .build(),
    );
    if thread.is_resolved {
        head.append(&tag(n_("Resolved")));
    }
    if thread.is_outdated {
        head.append(&tag(n_("Outdated")));
    }
    boxed.append(&head);
    if let Some(text) = thread.comments.first().map(|first| first.diff_hunk.as_str()).filter(|text| !text.is_empty()) {
        boxed.append(&hunk(text));
    }
    for (reply, body) in thread.comments.iter().zip(bodies) {
        let content = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build();
        let who = line(&reply.author, &ctx.ago(&reply.created_at), "convo-dim");
        if !reply.association.is_empty() {
            who.append(&tag(&reply.association));
        }
        content.append(&who);
        content.append(&build(body, &ctx.web_base, ""));
        if let Some(under) = footer(&reply.id) {
            content.append(&under);
        }
        let reply_row = gtk::Box::builder().spacing(8).css_classes(["convo-reply"]).build();
        reply_row.append(&circle(&reply.author, 22));
        reply_row.append(&content);
        boxed.append(&reply_row);
    }
    boxed.upcast()
}

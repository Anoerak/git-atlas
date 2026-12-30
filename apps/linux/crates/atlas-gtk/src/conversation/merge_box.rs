//! The box at the end of the page: what stands between the pull request and a merge, or how it ended.

use atlas_github::conversation_view::{MergeTone, merge_rows};
use atlas_github::pull_conversation::PullConversation;
use atlas_github::pull_detail::PullRequestDetail;
use atlas_github::pull_request::{MergeableState, ReviewState};
use gtk::prelude::*;

use super::ctx::Ctx;

/// `None` when there is nothing to say. Review, checks and conflicts come from the detail, which may not have arrived yet. `controls` are
/// the merge buttons, which go at the foot of the box.
pub fn build(
    ctx: &Ctx,
    conversation: &PullConversation,
    detail: Option<&PullRequestDetail>,
    controls: Option<gtk::Widget>,
) -> Option<gtk::Widget> {
    let (checks, review, mergeable) = detail.map_or((&[][..], ReviewState::None, MergeableState::Unknown), |detail| {
        (detail.checks.as_slice(), detail.review, detail.mergeable)
    });
    let rows = merge_rows(conversation, checks, review, mergeable, &|stamp| ctx.ago(stamp));
    if rows.is_empty() && controls.is_none() {
        return None;
    }
    let boxed =
        gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["convo-box", "convo-merge"]).build();
    for row in rows {
        let tone = match row.tone {
            MergeTone::Ok => "tone-passing",
            MergeTone::Bad => "tone-failing",
            MergeTone::Wait => "tone-running",
            MergeTone::None => "tone-muted",
        };
        let line = gtk::Box::builder().spacing(8).css_classes(["convo-merge-row"]).build();
        line.append(&gtk::Label::builder().label("●").css_classes([tone]).build());
        line.append(&gtk::Label::builder().label(&row.title).xalign(0.0).css_classes(["convo-who"]).build());
        if !row.sub.is_empty() {
            line.append(
                &gtk::Label::builder().label(&row.sub).xalign(0.0).wrap(true).css_classes(["convo-dim"]).build(),
            );
        }
        boxed.append(&line);
    }
    if let Some(controls) = controls {
        boxed.append(&controls);
    }
    Some(boxed.upcast())
}

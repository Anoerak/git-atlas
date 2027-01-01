//! The order and the wording of the conversation page. Port of pull-page.swift (the HTML there is the window's job here).

use atlas_core::text::{n_, tl};
use atlas_core::{tlf, tlnf};

use crate::hosts::service;
use crate::html_body::{Body, parse_body};
use crate::pull_conversation::{ConversationComment, PullConversation, PullReview, ReviewThread, ReviewVerdict};
use crate::pull_detail::{CheckItem, CheckStatus, Lifecycle};
use crate::pull_request::{MergeableState, ReviewState};

/// A conversation with each of its `bodyHTML` already read into blocks, so that the window does no parsing. `comments`, `reviews` and `threads`
/// run in the order of the same lists in `conversation`, and each thread has one body for each of its comments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub conversation: PullConversation,
    pub description: Body,
    pub comments: Vec<Body>,
    pub reviews: Vec<Body>,
    pub threads: Vec<Vec<Body>>,
}

pub fn render(conversation: PullConversation) -> Rendered {
    Rendered {
        description: parse_body(&conversation.description_html),
        comments: conversation.comments.iter().map(|comment| parse_body(&comment.html)).collect(),
        reviews: conversation.reviews.iter().map(|review| parse_body(&review.html)).collect(),
        threads: conversation
            .threads
            .iter()
            .map(|thread| thread.comments.iter().map(|comment| parse_body(&comment.html)).collect())
            .collect(),
        conversation,
    }
}

/// Something on the page after the description, in the order GitHub shows it: by the time of its first comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry<'a> {
    Comment(&'a ConversationComment),
    Review(&'a PullReview),
    Thread(&'a ReviewThread),
}

impl Entry<'_> {
    pub fn date(&self) -> &str {
        match self {
            Self::Comment(comment) => &comment.created_at,
            Self::Review(review) => &review.submitted_at,
            Self::Thread(thread) => thread.comments.first().map_or("", |comment| comment.created_at.as_str()),
        }
    }
}

/// Comments, reviews and threads together, oldest first; the ones that came at the same time keep the order comments, reviews, threads.
pub fn timeline(conversation: &PullConversation) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = conversation.comments.iter().map(Entry::Comment).collect();
    entries.extend(conversation.reviews.iter().map(Entry::Review));
    entries.extend(conversation.threads.iter().map(Entry::Thread));
    entries.sort_by(|a, b| a.date().cmp(b.date()));
    entries
}

/// "3 more items are on GitHub." when what was read is shorter than what GitHub counts; nothing otherwise.
pub fn hidden_note(conversation: &PullConversation) -> Option<String> {
    let hidden = (conversation.comment_count - conversation.comments.len() as i64).max(0)
        + (conversation.review_count - conversation.reviews.len() as i64).max(0)
        + (conversation.thread_count - conversation.threads.len() as i64).max(0);
    (hidden > 0).then(|| {
        tlnf!("{count} more item is on {service}.", "{count} more items are on {service}.", hidden, service = service())
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateMark {
    Draft,
    Merged,
    Closed,
    Open,
}

impl StateMark {
    pub fn text(self) -> &'static str {
        match self {
            Self::Draft => n_("Draft"),
            Self::Merged => n_("Merged"),
            Self::Closed => n_("Closed"),
            // No `n_`: the window translates this one with the "state" context, apart from the "Open" buttons.
            Self::Open => "Open",
        }
    }
}

pub fn state_mark(conversation: &PullConversation) -> StateMark {
    match (conversation.lifecycle, conversation.is_draft) {
        (Lifecycle::Open, true) => StateMark::Draft,
        (Lifecycle::Open, false) => StateMark::Open,
        (Lifecycle::Merged, _) => StateMark::Merged,
        (Lifecycle::Closed, _) => StateMark::Closed,
    }
}

/// "{author} wants to merge 3 commits into {base} from {branch}": the names are left for the window to put in and style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headline {
    pub author: String,
    pub sentence: String,
    pub base: String,
    pub branch: String,
}

pub fn headline(conversation: &PullConversation) -> Headline {
    let count = conversation.commit_count;
    Headline {
        author: conversation.author.clone(),
        sentence: if conversation.lifecycle == Lifecycle::Merged {
            tlnf!(
                "{author} merged {count} commit into {base} from {branch}",
                "{author} merged {count} commits into {base} from {branch}",
                count
            )
        } else {
            tlnf!(
                "{author} wants to merge {count} commit into {base} from {branch}",
                "{author} wants to merge {count} commits into {base} from {branch}",
                count
            )
        },
        base: conversation.base.clone(),
        branch: conversation.branch.clone(),
    }
}

/// What a reviewer did, as the line says it after their name.
pub fn review_said(verdict: ReviewVerdict) -> &'static str {
    match verdict {
        // Translators: this and the four after it come right after the name of a reviewer, on the same line.
        ReviewVerdict::Approved => n_("approved these changes"),
        ReviewVerdict::ChangesRequested => n_("requested changes"),
        ReviewVerdict::Dismissed => n_("had a review dismissed"),
        ReviewVerdict::Pending => n_("has a pending review"),
        ReviewVerdict::Commented => n_("reviewed"),
    }
}

/// "src/a.rs:14", or the path alone when GitHub gave no line (its code has changed since).
pub fn thread_place(thread: &ReviewThread) -> String {
    thread.line.map_or_else(|| thread.path.clone(), |line| format!("{}:{line}", thread.path))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunkKind {
    At,
    Add,
    Del,
    Context,
}

/// The last six lines of the diff a thread is about, each with what it is.
pub fn hunk_lines(hunk: &str) -> Vec<(HunkKind, &str)> {
    let lines: Vec<&str> = hunk.split('\n').collect();
    let from = lines.len().saturating_sub(6);
    lines[from..]
        .iter()
        .map(|line| {
            let kind = if line.starts_with("@@") {
                HunkKind::At
            } else if line.starts_with('+') {
                HunkKind::Add
            } else if line.starts_with('-') {
                HunkKind::Del
            } else {
                HunkKind::Context
            };
            (kind, *line)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeTone {
    Ok,
    Bad,
    Wait,
    None,
}

/// One line of the box at the end of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRow {
    pub tone: MergeTone,
    pub title: String,
    pub sub: String,
}

fn row(tone: MergeTone, title: &str, sub: &str) -> MergeRow {
    MergeRow { tone, title: title.to_string(), sub: sub.to_string() }
}

/// What stands between the pull request and a merge: the outcome for a merged or closed one, else review, checks and the branch.
pub fn merge_rows(
    conversation: &PullConversation,
    checks: &[CheckItem],
    review: ReviewState,
    mergeable: MergeableState,
    ago: &dyn Fn(&str) -> String,
) -> Vec<MergeRow> {
    match conversation.lifecycle {
        Lifecycle::Merged => {
            let when = conversation.merged_at.as_deref().map(ago);
            let sub = match (conversation.merged_by.as_deref(), when) {
                // Translators: under "Merged": who merged it, then when, such as "by mira 3 days ago".
                (Some(who), Some(when)) => tlf!("by {who} {when}", who = who, when = when),
                // Translators: under "Merged": who merged it.
                (Some(who), None) => tlf!("by {who}", who = who),
                (None, when) => when.unwrap_or_default(),
            };
            return vec![row(MergeTone::Ok, &tl("Merged"), &sub)];
        }
        Lifecycle::Closed => {
            return vec![row(
                MergeTone::Bad,
                &tl("Closed without merging"),
                &conversation.closed_at.as_deref().map(ago).unwrap_or_default(),
            )];
        }
        Lifecycle::Open => {}
    }
    let mut rows = Vec::new();
    match review {
        ReviewState::Approved => rows.push(row(MergeTone::Ok, &tl("Changes approved"), "")),
        ReviewState::ChangesRequested => rows.push(row(
            MergeTone::Bad,
            &tl("Changes requested"),
            &tl("Reviewers asked for changes before it can merge."),
        )),
        ReviewState::Required => {
            rows.push(row(MergeTone::Wait, &tl("Review required"), &tl("A review is needed before it can merge.")))
        }
        ReviewState::None => {}
    }
    if !checks.is_empty() {
        let total = checks.len();
        let failed = checks.iter().filter(|check| check.status == CheckStatus::Failed).count();
        let pending =
            checks.iter().filter(|check| matches!(check.status, CheckStatus::Running | CheckStatus::Queued)).count();
        rows.push(if failed > 0 {
            let title =
                tlnf!("{failed} of {count} checks failed", "{failed} of {count} checks failed", total, failed = failed);
            row(MergeTone::Bad, &title, "")
        } else if pending > 0 {
            let title = tlnf!(
                "{pending} of {count} checks still running",
                "{pending} of {count} checks still running",
                total,
                pending = pending
            );
            row(MergeTone::Wait, &title, "")
        } else {
            row(
                MergeTone::Ok,
                &tl("All checks have passed"),
                &tlnf!("{count} successful check", "{count} successful checks", total),
            )
        });
    }
    let status = conversation.merge_status.as_str();
    if conversation.is_draft {
        rows.push(row(MergeTone::None, &tl("This pull request is still a draft"), ""));
    } else if status == "DIRTY" || mergeable == MergeableState::Conflicting {
        rows.push(row(MergeTone::Bad, &tl("This branch has conflicts that must be resolved"), ""));
    } else if status == "BEHIND" {
        rows.push(row(MergeTone::Wait, &tl("This branch is out of date with the base branch"), ""));
    } else if status == "BLOCKED" {
        rows.push(row(MergeTone::Wait, &tl("Merging is blocked"), &tl("Required reviews or checks are missing.")));
    } else if status == "CLEAN" || mergeable == MergeableState::Mergeable {
        rows.push(row(MergeTone::Ok, &tl("This branch has no conflicts with the base branch"), ""));
    }
    rows
}

/// Who it is assigned to and its milestone, as one line, or nothing when it has neither.
pub fn assigned_line(conversation: &PullConversation) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if !conversation.assignees.is_empty() {
        parts.push(tlf!("Assigned to {names}", names = conversation.assignees.join(", ")));
    }
    if let Some(milestone) = &conversation.milestone {
        parts.push(tlf!("Milestone {name}", name = milestone));
    }
    (!parts.is_empty()).then(|| parts.join("  \u{b7}  "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull_conversation::map_pull_conversation;
    use serde_json::json;

    fn conversation(extra: serde_json::Value) -> PullConversation {
        let mut node = json!({"number": 1, "state": "OPEN", "commits": {"totalCount": 3}, "headRefName": "feature/x", "baseRefName": "main", "author": {"login": "mira"}});
        for (key, value) in extra.as_object().unwrap() {
            node[key] = value.clone();
        }
        map_pull_conversation(&node, "a/b").unwrap()
    }

    fn check(status: CheckStatus) -> CheckItem {
        CheckItem { name: "c".into(), status, started_at: None, completed_at: None }
    }

    fn ago(stamp: &str) -> String {
        format!("ago:{stamp}")
    }

    fn titles(rows: &[MergeRow]) -> Vec<&str> {
        rows.iter().map(|row| row.title.as_str()).collect()
    }

    #[test]
    fn the_page_runs_oldest_first_across_comments_reviews_and_threads() {
        let found = conversation(json!({
            "comments": {"nodes": [{"id": "C2", "createdAt": "2026-12-16T12:00:00Z"}, {"id": "C1", "createdAt": "2026-12-16T09:00:00Z"}]},
            "reviews": {"nodes": [{"id": "R1", "state": "COMMENTED", "submittedAt": "2026-12-16T10:00:00Z"}]},
            "reviewThreads": {"nodes": [{"id": "T1", "comments": {"nodes": [{"id": "TC", "createdAt": "2026-12-16T11:00:00Z"}]}}, {"id": "T0", "comments": {"nodes": []}}]},
        }));
        let order: Vec<String> = timeline(&found)
            .iter()
            .map(|entry| match entry {
                Entry::Comment(c) => c.id.clone(),
                Entry::Review(r) => r.id.clone(),
                Entry::Thread(t) => t.id.clone(),
            })
            .collect();
        assert_eq!(order, ["T0", "C1", "R1", "T1", "C2"], "a thread with no comment has no date and goes first");
    }

    #[test]
    fn what_is_missing_from_what_was_read_is_counted_once() {
        let found = conversation(
            json!({"comments": {"totalCount": 52, "nodes": [{"id": "C"}]}, "reviews": {"totalCount": 0, "nodes": []}}),
        );
        assert_eq!(hidden_note(&found).as_deref(), Some("51 more items are on GitHub."));
        let one = conversation(json!({"comments": {"totalCount": 2, "nodes": [{"id": "C"}]}}));
        assert_eq!(hidden_note(&one).as_deref(), Some("1 more item is on GitHub."));
        assert_eq!(hidden_note(&conversation(json!({}))), None);
    }

    #[test]
    fn the_state_and_the_headline_follow_the_lifecycle() {
        assert_eq!(state_mark(&conversation(json!({}))), StateMark::Open);
        assert_eq!(state_mark(&conversation(json!({"isDraft": true}))), StateMark::Draft);
        assert_eq!(state_mark(&conversation(json!({"state": "MERGED", "isDraft": true}))), StateMark::Merged);
        assert_eq!(state_mark(&conversation(json!({"state": "CLOSED"}))), StateMark::Closed);
        let open = headline(&conversation(json!({})));
        assert_eq!(
            (open.sentence.as_str(), open.base.as_str(), open.branch.as_str()),
            ("{author} wants to merge 3 commits into {base} from {branch}", "main", "feature/x")
        );
        let merged = headline(&conversation(json!({"state": "MERGED", "commits": {"totalCount": 1}})));
        assert_eq!(merged.sentence, "{author} merged 1 commit into {base} from {branch}");
    }

    #[test]
    fn a_thread_names_its_place_and_shows_the_last_six_lines_of_its_hunk() {
        let thread = |line: Option<i64>| ReviewThread {
            id: "T".into(),
            path: "src/a.rs".into(),
            line,
            is_resolved: false,
            is_outdated: false,
            comments: vec![],
        };
        assert_eq!(thread_place(&thread(Some(14))), "src/a.rs:14");
        assert_eq!(thread_place(&thread(None)), "src/a.rs");
        let lines = hunk_lines("@@ -1 +1 @@\n a\n b\n c\n-d\n+e\n f\n+g");
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0], (HunkKind::Context, " b"));
        assert_eq!(
            lines.iter().map(|line| line.0).collect::<Vec<_>>(),
            [HunkKind::Context, HunkKind::Context, HunkKind::Del, HunkKind::Add, HunkKind::Context, HunkKind::Add]
        );
        assert_eq!(hunk_lines("@@ -1 +1 @@\n+x")[0].0, HunkKind::At);
    }

    #[test]
    fn the_box_of_a_merged_or_closed_pull_request_is_its_outcome_alone() {
        let merged = conversation(json!({"state": "MERGED", "mergedBy": {"login": "priya"}, "mergedAt": "T1"}));
        assert_eq!(
            merge_rows(
                &merged,
                &[check(CheckStatus::Failed)],
                ReviewState::Required,
                MergeableState::Conflicting,
                &ago
            ),
            [row(MergeTone::Ok, "Merged", "by priya ago:T1")]
        );
        let bare = conversation(json!({"state": "MERGED"}));
        assert_eq!(
            merge_rows(&bare, &[], ReviewState::None, MergeableState::Unknown, &ago),
            [row(MergeTone::Ok, "Merged", "")]
        );
        let closed = conversation(json!({"state": "CLOSED", "closedAt": "T2"}));
        assert_eq!(
            merge_rows(&closed, &[], ReviewState::None, MergeableState::Unknown, &ago),
            [row(MergeTone::Bad, "Closed without merging", "ago:T2")]
        );
    }

    #[test]
    fn the_box_of_an_open_pull_request_gives_review_then_checks_then_the_branch() {
        let open = conversation(json!({"mergeStateStatus": "BLOCKED"}));
        let rows = merge_rows(
            &open,
            &[check(CheckStatus::Passed), check(CheckStatus::Failed), check(CheckStatus::Running)],
            ReviewState::ChangesRequested,
            MergeableState::Mergeable,
            &ago,
        );
        assert_eq!(titles(&rows), ["Changes requested", "1 of 3 checks failed", "Merging is blocked"]);
        assert_eq!(rows[2].tone, MergeTone::Wait);
        let waiting = merge_rows(
            &open,
            &[check(CheckStatus::Queued), check(CheckStatus::Passed)],
            ReviewState::Required,
            MergeableState::Unknown,
            &ago,
        );
        assert_eq!(titles(&waiting), ["Review required", "1 of 2 checks still running", "Merging is blocked"]);
        let clean = conversation(json!({"mergeStateStatus": "CLEAN"}));
        let done =
            merge_rows(&clean, &[check(CheckStatus::Passed)], ReviewState::Approved, MergeableState::Mergeable, &ago);
        assert_eq!(
            titles(&done),
            ["Changes approved", "All checks have passed", "This branch has no conflicts with the base branch"]
        );
        assert_eq!(done[1].sub, "1 successful check");
        assert_eq!(merge_rows(&clean, &[], ReviewState::None, MergeableState::Unknown, &ago).len(), 1);
    }

    #[test]
    fn the_branch_row_picks_the_first_matching_case() {
        let rows =
            |extra, mergeable| titles_of(&merge_rows(&conversation(extra), &[], ReviewState::None, mergeable, &ago));
        fn titles_of(rows: &[MergeRow]) -> Vec<String> {
            rows.iter().map(|row| row.title.clone()).collect()
        }
        assert_eq!(
            rows(json!({"isDraft": true, "mergeStateStatus": "DIRTY"}), MergeableState::Conflicting),
            ["This pull request is still a draft"]
        );
        assert_eq!(
            rows(json!({"mergeStateStatus": "CLEAN"}), MergeableState::Conflicting),
            ["This branch has conflicts that must be resolved"]
        );
        assert_eq!(
            rows(json!({"mergeStateStatus": "DIRTY"}), MergeableState::Unknown),
            ["This branch has conflicts that must be resolved"]
        );
        assert_eq!(
            rows(json!({"mergeStateStatus": "BEHIND"}), MergeableState::Mergeable),
            ["This branch is out of date with the base branch"]
        );
        assert_eq!(
            rows(json!({"mergeStateStatus": "UNSTABLE"}), MergeableState::Mergeable),
            ["This branch has no conflicts with the base branch"]
        );
        assert!(rows(json!({"mergeStateStatus": "UNKNOWN"}), MergeableState::Unknown).is_empty());
    }

    #[test]
    fn every_body_is_read_in_the_order_of_its_list() {
        let found = conversation(json!({
            "bodyHTML": "<p>desc</p>",
            "comments": {"nodes": [{"id": "C1", "bodyHTML": "<p>one</p>"}, {"id": "C2", "bodyHTML": ""}]},
            "reviews": {"nodes": [{"id": "R1", "state": "COMMENTED", "bodyHTML": "<h2>r</h2>"}]},
            "reviewThreads": {"nodes": [{"id": "T1", "comments": {"nodes": [{"id": "A", "bodyHTML": "<p>a</p>"}, {"id": "B", "bodyHTML": "<p>b</p>"}]}}, {"id": "T2", "comments": {"nodes": []}}]},
        }));
        let rendered = render(found);
        assert_eq!(rendered.description.blocks.len(), 1);
        assert_eq!(
            (rendered.comments.len(), rendered.comments[0].blocks.len(), rendered.comments[1].blocks.len()),
            (2, 1, 0)
        );
        assert_eq!(
            (rendered.reviews.len(), rendered.threads.len(), rendered.threads[0].len(), rendered.threads[1].len()),
            (1, 2, 2, 0)
        );
    }

    #[test]
    fn a_reviewer_says_what_they_did() {
        assert_eq!(review_said(ReviewVerdict::Approved), "approved these changes");
        assert_eq!(review_said(ReviewVerdict::ChangesRequested), "requested changes");
        assert_eq!(review_said(ReviewVerdict::Dismissed), "had a review dismissed");
        assert_eq!(review_said(ReviewVerdict::Pending), "has a pending review");
        assert_eq!(review_said(ReviewVerdict::Commented), "reviewed");
    }

    #[test]
    fn who_it_is_assigned_to_and_the_milestone_are_one_line_or_nothing() {
        assert_eq!(assigned_line(&conversation(json!({}))), None);
        let both = conversation(
            json!({"assignees": {"nodes": [{"login": "priya-n"}, {"login": "mira-k"}]}, "milestone": {"title": "v0.2"}}),
        );
        assert_eq!(assigned_line(&both).as_deref(), Some("Assigned to priya-n, mira-k  \u{b7}  Milestone v0.2"));
        assert_eq!(
            assigned_line(&conversation(json!({"milestone": {"title": "v0.2"}}))).as_deref(),
            Some("Milestone v0.2")
        );
        assert_eq!(assigned_line(&conversation(json!({"milestone": {"title": ""}}))), None);
    }
}

//! What the inspector lists for a pull request, as plain rows: the header, the facts, the checks and the files. The list is built from
//! what is known now, the line of the table first and what GitHub says about it once that is read, so it is the same function for both.

use std::collections::HashSet;

use atlas_github::pull_detail::{CheckItem, CheckStatus, Lifecycle, PullRequestDetail};
use atlas_github::pull_request::{PullRequest, ReviewState};
use atlas_github::pull_request_state::{PrState, pr_state, review_text};

use super::model::Known;
use crate::details::files::{Line, lines};
use crate::i18n::{n_, tr, tr_f};
use crate::settings::FileView;

/// The colour of a text: one of the tones the theme gives the pull request columns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Text,
    Muted,
    Passing,
    Failing,
    Running,
    Waiting,
    Merged,
}

/// The icon at the start of the title.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    State(PrState),
    Merged,
    Closed,
    Plain,
}

/// What the inspector was asked to show. The table or the inbox gives what it has, so that the title is there before the read is done.
#[derive(Clone, PartialEq)]
pub struct Subject {
    pub repo: String,
    /// The number of the pull request or issue. None for a thread that has none, such as a CI run.
    pub number: Option<i64>,
    /// False for a thread that is not about a pull request, which has no detail to read.
    pub pull: bool,
    pub title: Option<String>,
    pub fallback: Option<PullRequest>,
    /// The sentence of the inbox about why the thread is there.
    pub reason: Option<String>,
    /// What the inbox knows of a thread that is not a pull request: its type and when it was updated.
    pub facts: Vec<(&'static str, String)>,
    /// Its page in the browser, which the link to copy is until GitHub has told the address of the pull request.
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Row {
    Title { mark: Mark, title: String, line: String },
    Fact { label: &'static str, text: String, tone: Tone, mono: bool },
    Section { title: &'static str, note: Option<(String, Tone)>, view: Option<FileView> },
    Check { name: String, status: CheckStatus, time: String },
    Note { text: String, tone: Tone },
    File(Line),
}

fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn mark(detail: Option<&PullRequestDetail>, fallback: Option<&PullRequest>) -> Mark {
    match (detail, fallback) {
        (Some(detail), _) => match detail.lifecycle {
            Lifecycle::Merged => Mark::Merged,
            Lifecycle::Closed => Mark::Closed,
            Lifecycle::Open => Mark::State(if detail.is_draft { PrState::Draft } else { PrState::Open }),
        },
        (None, Some(pr)) => Mark::State(pr_state(pr)),
        (None, None) => Mark::Plain,
    }
}

fn review_fact(detail: Option<&PullRequestDetail>, fallback: Option<&PullRequest>) -> Option<Row> {
    let fact = |label, text: String, tone| Some(Row::Fact { label, text, tone, mono: false });
    match (detail, fallback) {
        (Some(detail), _) => match detail.lifecycle {
            Lifecycle::Merged => fact(n_("State"), tr("Merged"), Tone::Merged),
            Lifecycle::Closed => fact(n_("State"), tr("Closed without merging"), Tone::Failing),
            Lifecycle::Open if !detail.requested_reviewers.is_empty() => fact(
                n_("Review"),
                tr_f!("Waiting for {names}", names = detail.requested_reviewers.join(", ")),
                Tone::Waiting,
            ),
            Lifecycle::Open => {
                let text =
                    if detail.is_draft { tr("Draft").to_string() } else { capitalised(review_text(detail.review)) };
                fact(
                    n_("Review"),
                    text,
                    if detail.review == ReviewState::Approved { Tone::Passing } else { Tone::Text },
                )
            }
        },
        (None, Some(pr)) => {
            let state = pr_state(pr);
            let tone = match state {
                PrState::Waiting => Tone::Waiting,
                PrState::ChangesRequested => Tone::Running,
                PrState::Approved => Tone::Passing,
                PrState::Draft | PrState::Open => Tone::Muted,
            };
            fact(n_("Review"), state.text().into(), tone)
        }
        (None, None) => None,
    }
}

fn checks(detail: &PullRequestDetail, now_ms: i64, rows: &mut Vec<Row>) {
    let total = detail.checks.len();
    let count = |wanted: &[CheckStatus]| {
        detail.checks.iter().filter(|check: &&CheckItem| wanted.contains(&check.status)).count()
    };
    let (failed, pending) = (count(&[CheckStatus::Failed]), count(&[CheckStatus::Running, CheckStatus::Queued]));
    let note = if failed > 0 {
        (tr_f!("{failed} of {total} failed", failed = failed, total = total), Tone::Failing)
    } else if pending > 0 {
        (tr_f!("{pending} of {total} running", pending = pending, total = total), Tone::Running)
    } else {
        (tr_f!("{passed} of {total} passed", passed = total - failed - pending, total = total), Tone::Passing)
    };
    rows.push(Row::Section { title: n_("Checks"), note: Some(note), view: None });
    for check in &detail.checks {
        let time =
            if check.status == CheckStatus::Queued { tr("queued") } else { check.duration(now_ms).unwrap_or_default() };
        rows.push(Row::Check { name: check.name.clone(), status: check.status, time });
    }
}

fn plain(subject: &Subject) -> Vec<Row> {
    let title = subject.title.clone().unwrap_or_else(|| subject.repo.clone());
    let line = format!("{}{}", subject.repo, subject.number.map(|number| format!(" #{number}")).unwrap_or_default());
    let mut rows = vec![Row::Title { mark: Mark::Plain, title, line }];
    let facts = subject.reason.iter().map(|reason| (n_("Reason"), reason.clone())).chain(subject.facts.iter().cloned());
    rows.extend(facts.map(|(label, text)| Row::Fact { label, text, tone: Tone::Text, mono: false }));
    rows
}

/// The rows for `subject` with what the model knows. `ago` turns a timestamp into "3 min ago" or "on 17 Dec".
pub fn plan(
    subject: &Subject,
    known: &Known,
    now_ms: i64,
    view: FileView,
    folded: &HashSet<String>,
    ago: &dyn Fn(&str) -> String,
) -> Vec<Row> {
    let (true, Some(number)) = (subject.pull, subject.number) else { return plain(subject) };
    let detail = known.value.as_deref();
    let fallback = subject.fallback.as_ref();
    let title = detail
        .map(|d| d.title.clone())
        .or_else(|| fallback.map(|pr| pr.title.clone()))
        .or_else(|| subject.title.clone())
        .unwrap_or_else(|| format!("{} #{number}", subject.repo));
    let author = detail.map(|d| d.author.clone()).or_else(|| fallback.map(|pr| pr.author.clone()));
    let created = detail
        .map(|d| d.created_at.clone())
        .or_else(|| fallback.map(|pr| pr.created_at.clone()))
        .map(|at| ago(&at))
        .filter(|text| !text.is_empty());
    let name = subject.repo.rsplit('/').next().unwrap_or(&subject.repo);
    let line = match (author, created) {
        (Some(who), Some(when)) => {
            tr_f!("{name} #{number} by {who}, opened {when}", name = name, number = number, who = who, when = when)
        }
        (Some(who), None) => tr_f!("{name} #{number} by {who}", name = name, number = number, who = who),
        (None, Some(when)) => tr_f!("{name} #{number}, opened {when}", name = name, number = number, when = when),
        (None, None) => format!("{name} #{number}"),
    };
    let mut rows = vec![Row::Title { mark: mark(detail, fallback), title, line }];
    if let Some(reason) = &subject.reason {
        rows.push(Row::Fact { label: n_("Reason"), text: reason.clone(), tone: Tone::Text, mono: false });
    }
    let branch = match detail {
        Some(detail) if !detail.branch.is_empty() => Some(format!("{} \u{2192} {}", detail.branch, detail.base)),
        _ => fallback.filter(|pr| !pr.branch.is_empty()).map(|pr| pr.branch.clone()),
    };
    if let Some(text) = branch {
        rows.push(Row::Fact { label: n_("Branch"), text, tone: Tone::Text, mono: true });
    }
    rows.extend(review_fact(detail, fallback));
    if let Some(detail) = detail {
        let text = format!(
            "{} +{} \u{2212}{}",
            plural(detail.changed_files as usize, "file"),
            detail.additions,
            detail.deletions
        );
        rows.push(Row::Fact { label: n_("Changes"), text, tone: Tone::Text, mono: false });
        if detail.checks.is_empty() {
            rows.push(Row::Note { text: tr("No checks"), tone: Tone::Muted });
        } else {
            checks(detail, now_ms, &mut rows);
        }
        if !detail.files.is_empty() {
            rows.push(Row::Section { title: n_("Files changed"), note: None, view: Some(view) });
            rows.extend(lines(&detail.files, view, folded).into_iter().map(Row::File));
            if (detail.files.len() as i64) < detail.changed_files {
                rows.push(Row::Note {
                    text: tr_f!(
                        "Showing {shown} of {total} files",
                        shown = detail.files.len(),
                        total = detail.changed_files
                    ),
                    tone: Tone::Muted,
                });
            }
        }
    } else if known.error.is_none() {
        rows.push(Row::Note { text: tr("Reading the pull request\u{2026}"), tone: Tone::Muted });
    }
    if let Some(error) = &known.error {
        rows.push(Row::Note { text: error.clone(), tone: Tone::Failing });
    }
    rows
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use atlas_core::status::{ChangeStatus, FileChange};
    use atlas_github::pull_request::{ChecksState, MergeableState};

    use super::*;

    fn pull() -> PullRequest {
        PullRequest {
            number: 7,
            title: "Fix the thing".into(),
            url: "https://github.com/acme/tool/pull/7".into(),
            repo: "acme/tool".into(),
            is_draft: false,
            created_at: "2026-12-01T10:00:00Z".into(),
            updated_at: "2026-12-02T10:00:00Z".into(),
            author: "mira-k".into(),
            author_is_bot: false,
            branch: "fix-it".into(),
            is_cross_repository: false,
            labels: vec![],
            mergeable: MergeableState::Mergeable,
            checks: ChecksState::Success,
            check_counts: None,
            review: ReviewState::None,
            has_pending_review_requests: true,
            author_avatar: None,
        }
    }

    fn detail() -> PullRequestDetail {
        PullRequestDetail {
            number: 7,
            repo: "acme/tool".into(),
            title: "Fix the thing properly".into(),
            url: "https://github.com/acme/tool/pull/7".into(),
            lifecycle: Lifecycle::Open,
            is_draft: false,
            author: "mira-k".into(),
            created_at: "2026-12-01T10:00:00Z".into(),
            branch: "fix-it".into(),
            base: "main".into(),
            additions: 12,
            deletions: 3,
            changed_files: 2,
            review: ReviewState::Approved,
            mergeable: MergeableState::Mergeable,
            requested_reviewers: vec![],
            checks: vec![],
            files: vec![
                FileChange {
                    path: "src/a.rs".into(),
                    old_path: None,
                    status: ChangeStatus::M,
                    additions: Some(10),
                    deletions: Some(1),
                },
                FileChange {
                    path: "src/b.rs".into(),
                    old_path: None,
                    status: ChangeStatus::A,
                    additions: Some(2),
                    deletions: Some(2),
                },
            ],
        }
    }

    fn check(name: &str, status: CheckStatus, start: Option<&str>, end: Option<&str>) -> CheckItem {
        CheckItem { name: name.into(), status, started_at: start.map(Into::into), completed_at: end.map(Into::into) }
    }

    fn subject() -> Subject {
        Subject {
            repo: "acme/tool".into(),
            number: Some(7),
            pull: true,
            title: None,
            fallback: Some(pull()),
            reason: None,
            facts: vec![],
            url: None,
        }
    }

    fn known(detail: Option<PullRequestDetail>) -> Known {
        Known { value: detail.map(Rc::new), error: None }
    }

    fn rows_for(subject: &Subject, known: &Known) -> Vec<Row> {
        plan(subject, known, 0, FileView::List, &HashSet::new(), &|at| {
            if at.is_empty() { String::new() } else { "3 days ago".into() }
        })
    }

    fn facts(rows: &[Row]) -> Vec<(String, String)> {
        rows.iter()
            .filter_map(|row| {
                if let Row::Fact { label, text, .. } = row { Some((label.to_string(), text.clone())) } else { None }
            })
            .collect()
    }

    #[test]
    fn the_line_of_the_table_shows_at_once_with_a_note_that_the_rest_is_being_read() {
        let rows = rows_for(&subject(), &known(None));
        assert_eq!(
            rows[0],
            Row::Title {
                mark: Mark::State(PrState::Waiting),
                title: "Fix the thing".into(),
                line: "tool #7 by mira-k, opened 3 days ago".into()
            }
        );
        assert_eq!(facts(&rows), [("Branch".into(), "fix-it".into()), ("Review".into(), "Waiting for review".into())]);
        assert_eq!(
            rows.last(),
            Some(&Row::Note { text: "Reading the pull request\u{2026}".into(), tone: Tone::Muted })
        );
    }

    #[test]
    fn a_thread_without_a_line_of_the_table_has_only_what_the_inbox_gave() {
        let subject = Subject {
            fallback: None,
            title: Some("Bump the lockfile".into()),
            reason: Some("You were mentioned".into()),
            ..subject()
        };
        let rows = rows_for(&subject, &known(None));
        assert_eq!(
            rows[0],
            Row::Title { mark: Mark::Plain, title: "Bump the lockfile".into(), line: "tool #7".into() }
        );
        assert_eq!(facts(&rows), [("Reason".into(), "You were mentioned".into())]);
        let bare = Subject { title: None, ..subject };
        assert!(matches!(rows_for(&bare, &known(None)).remove(0), Row::Title { title, .. } if title == "acme/tool #7"));
    }

    #[test]
    fn a_thread_that_is_not_a_pull_request_lists_its_reason_type_and_time() {
        let subject = Subject {
            repo: "acme/tool".into(),
            number: Some(12),
            pull: false,
            title: Some("Release v2".into()),
            fallback: None,
            reason: Some("You were mentioned".into()),
            facts: vec![("Type", "Release".into()), ("Updated", "Tue, 15 Dec 2026, 16:25".into())],
            url: None,
        };
        let rows = rows_for(&subject, &known(None));
        assert_eq!(rows[0], Row::Title { mark: Mark::Plain, title: "Release v2".into(), line: "acme/tool #12".into() });
        assert_eq!(
            facts(&rows),
            [
                ("Reason".into(), "You were mentioned".into()),
                ("Type".into(), "Release".into()),
                ("Updated".into(), "Tue, 15 Dec 2026, 16:25".into())
            ]
        );
        assert_eq!(rows.len(), 4);
    }

    #[test]
    fn what_github_says_replaces_the_line_of_the_table() {
        let mut found = detail();
        found.requested_reviewers = vec!["Ana".into(), "bo".into()];
        let rows = rows_for(&subject(), &known(Some(found)));
        assert!(matches!(&rows[0], Row::Title { title, .. } if title == "Fix the thing properly"));
        assert_eq!(
            facts(&rows),
            [
                ("Branch".into(), "fix-it \u{2192} main".into()),
                ("Review".into(), "Waiting for Ana, bo".into()),
                ("Changes".into(), "2 files +12 \u{2212}3".into())
            ]
        );
        assert!(rows.contains(&Row::Note { text: "No checks".into(), tone: Tone::Muted }));
        assert!(!rows.iter().any(|row| matches!(row, Row::Note { text, .. } if text.starts_with("Reading"))));
    }

    #[test]
    fn the_review_row_reads_as_macos_does_for_each_life_of_a_pull_request() {
        let review = |change: fn(&mut PullRequestDetail)| {
            let mut found = detail();
            change(&mut found);
            facts(&rows_for(&subject(), &known(Some(found))))
                .into_iter()
                .find(|(label, _)| label == "Review" || label == "State")
                .unwrap()
        };
        assert_eq!(review(|d| d.review = ReviewState::Approved), ("Review".into(), "Approved".into()));
        assert_eq!(review(|d| d.review = ReviewState::ChangesRequested), ("Review".into(), "Changes requested".into()));
        assert_eq!(review(|d| d.review = ReviewState::Required), ("Review".into(), "Review required".into()));
        assert_eq!(review(|d| d.review = ReviewState::None), ("Review".into(), "No review yet".into()));
        assert_eq!(review(|d| d.is_draft = true), ("Review".into(), "Draft".into()));
        assert_eq!(review(|d| d.lifecycle = Lifecycle::Merged), ("State".into(), "Merged".into()));
        assert_eq!(review(|d| d.lifecycle = Lifecycle::Closed), ("State".into(), "Closed without merging".into()));
    }

    #[test]
    fn merged_and_closed_get_their_own_mark_and_a_draft_the_draft_one() {
        let mark_of = |change: fn(&mut PullRequestDetail)| {
            let mut found = detail();
            change(&mut found);
            match rows_for(&subject(), &known(Some(found))).remove(0) {
                Row::Title { mark, .. } => mark,
                other => panic!("{:?}", matches!(other, Row::Title { .. })),
            }
        };
        assert_eq!(mark_of(|d| d.lifecycle = Lifecycle::Merged), Mark::Merged);
        assert_eq!(mark_of(|d| d.lifecycle = Lifecycle::Closed), Mark::Closed);
        assert_eq!(mark_of(|d| d.is_draft = true), Mark::State(PrState::Draft));
        assert_eq!(mark_of(|_| {}), Mark::State(PrState::Open));
    }

    #[test]
    fn checks_are_summed_by_the_worst_first_and_each_has_its_time() {
        let mut found = detail();
        found.checks = vec![
            check("build", CheckStatus::Passed, Some("2026-12-01T10:00:00Z"), Some("2026-12-01T10:01:12Z")),
            check("lint", CheckStatus::Failed, Some("2026-12-01T10:00:00Z"), Some("2026-12-01T10:00:09Z")),
            check("deploy", CheckStatus::Queued, None, None),
            check("e2e", CheckStatus::Running, None, None),
        ];
        let rows = rows_for(&subject(), &known(Some(found.clone())));
        assert!(rows.contains(&Row::Section {
            title: "Checks",
            note: Some(("1 of 4 failed".into(), Tone::Failing)),
            view: None
        }));
        let times: Vec<_> = rows
            .iter()
            .filter_map(|row| {
                if let Row::Check { name, time, .. } = row { Some((name.as_str(), time.as_str())) } else { None }
            })
            .collect();
        assert_eq!(times, [("build", "1m 12s"), ("lint", "9s"), ("deploy", "queued"), ("e2e", "")]);
        found.checks.retain(|check| check.status != CheckStatus::Failed);
        let rows = rows_for(&subject(), &known(Some(found.clone())));
        assert!(rows.contains(&Row::Section {
            title: "Checks",
            note: Some(("2 of 3 running".into(), Tone::Running)),
            view: None
        }));
        found.checks.retain(|check| check.status == CheckStatus::Passed);
        let rows = rows_for(&subject(), &known(Some(found)));
        assert!(rows.contains(&Row::Section {
            title: "Checks",
            note: Some(("1 of 1 passed".into(), Tone::Passing)),
            view: None
        }));
    }

    #[test]
    fn a_pull_request_with_more_files_than_were_read_says_how_many_are_shown() {
        let mut found = detail();
        found.changed_files = 640;
        let rows = rows_for(&subject(), &known(Some(found)));
        assert_eq!(rows.last(), Some(&Row::Note { text: "Showing 2 of 640 files".into(), tone: Tone::Muted }));
        assert!(rows.contains(&Row::Section { title: "Files changed", note: None, view: Some(FileView::List) }));
        assert_eq!(rows.iter().filter(|row| matches!(row, Row::File(_))).count(), 2);
    }

    #[test]
    fn a_failure_is_shown_last_and_stops_the_note_about_reading() {
        let failed = Known { value: None, error: Some("GitHub rate limit reached".into()) };
        let rows = rows_for(&subject(), &failed);
        assert_eq!(rows.last(), Some(&Row::Note { text: "GitHub rate limit reached".into(), tone: Tone::Failing }));
        assert!(!rows.iter().any(|row| matches!(row, Row::Note { tone: Tone::Muted, .. })));
        let kept = Known { value: Some(Rc::new(detail())), error: Some("later read failed".into()) };
        assert_eq!(
            rows_for(&subject(), &kept).last(),
            Some(&Row::Note { text: "later read failed".into(), tone: Tone::Failing })
        );
    }
}

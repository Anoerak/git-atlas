//! The lines of the merge dialog: what the trial merge found, as rows with a tone, the line under the title and whether the button
//! may be pressed. Port of the rows of merge-dialog.swift; the words come from `merge_text`.

use crate::commit::short_hash;
use crate::compare_model::MergePreview;
use crate::merge_text::{incoming_summary, merge_conflict_title, overlap_text, staged_block};
use crate::ref_actions::MergeMode;
use crate::text::tl;
use crate::{tlf, tlnf};

/// Conflicted files named one by one before the rest is counted.
const CONFLICTS_SHOWN: usize = 8;
/// Staged and overlapping files named in the note of their row.
const STAGED_NAMED: usize = 2;
const OVERLAP_NAMED: usize = 3;

/// What the dialog knows: the trial merge is still being read, it could not be read, or its answer.
#[derive(Debug, Clone, Copy)]
pub enum MergeState<'a> {
    Reading,
    Failed(&'a str),
    Ready(&'a MergePreview),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowTone {
    Ok,
    Warn,
    Busy,
    Plain,
}

impl RowTone {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Busy => "busy",
            Self::Plain => "plain",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRow {
    pub tone: RowTone,
    /// The kind of icon: file, more or dot; none for the icon of the tone.
    pub icon: Option<&'static str>,
    pub title: String,
    pub note: String,
    pub mono: bool,
}

impl MergeRow {
    fn new(tone: RowTone, title: impl Into<String>) -> Self {
        Self { tone, icon: None, title: title.into(), note: String::new(), mono: false }
    }

    fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// The line under the title, with the line counts apart so that the window can colour them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subtitle {
    pub text: String,
    pub lines: Option<(u32, u32)>,
}

pub fn merge_subtitle(state: MergeState) -> Subtitle {
    let plain = |text: String| Subtitle { text, lines: None };
    match state {
        MergeState::Reading => plain(tl("Checking what the merge would do…")),
        MergeState::Failed(_) => plain(String::new()),
        MergeState::Ready(preview) => {
            if preview.error.is_some() {
                return plain(String::new());
            }
            let summary = incoming_summary(preview);
            if !preview.supported || preview.incoming_count == 0 {
                return plain(summary);
            }
            Subtitle { text: summary, lines: Some((preview.additions, preview.deletions)) }
        }
    }
}

/// The button stays off while the trial runs, when nothing comes in, and when staged changes would block the merge commit. A trial
/// that failed does not stop the merge: git says why when it runs.
pub fn merge_blocked(state: MergeState, mode: MergeMode) -> bool {
    match state {
        MergeState::Reading => true,
        MergeState::Failed(_) => false,
        MergeState::Ready(preview) => preview.incoming_count == 0 || staged_block(preview, mode).is_some(),
    }
}

pub fn merge_rows(state: MergeState, mode: MergeMode) -> Vec<MergeRow> {
    match state {
        MergeState::Reading => vec![MergeRow::new(RowTone::Busy, tl("Checking what the merge would do…"))],
        MergeState::Failed(error) => vec![MergeRow::new(RowTone::Warn, error)],
        MergeState::Ready(preview) => preview_rows(preview, mode),
    }
}

fn preview_rows(preview: &MergePreview, mode: MergeMode) -> Vec<MergeRow> {
    if !preview.supported {
        return vec![MergeRow::new(
            RowTone::Warn,
            tl("This version of git cannot preview a merge. You can still merge."),
        )];
    }
    if let Some(error) = &preview.error {
        return vec![MergeRow::new(RowTone::Warn, error.as_str())];
    }
    let mut rows = Vec::new();
    let checked = tl("checked just now");
    let conflicts = preview.conflicts.len();
    if conflicts > 0 {
        rows.push(MergeRow::new(RowTone::Warn, merge_conflict_title(conflicts)).note(checked));
        for path in preview.conflicts.iter().take(CONFLICTS_SHOWN) {
            rows.push(MergeRow { mono: true, ..MergeRow::new(RowTone::Plain, path.as_str()).icon("file") });
        }
        if conflicts > CONFLICTS_SHOWN {
            rows.push(
                MergeRow::new(RowTone::Plain, tlf!("and {more} more", more = conflicts - CONFLICTS_SHOWN)).icon("more"),
            );
        }
    } else if preview.incoming_count > 0 {
        let title =
            if preview.fast_forward { tl("Can be fast-forwarded, nothing to resolve") } else { tl("No conflicts") };
        rows.push(MergeRow::new(RowTone::Ok, title).note(checked));
    }
    let block = staged_block(preview, mode);
    if let Some(text) = &block {
        rows.push(MergeRow::new(RowTone::Warn, text.as_str()).note(named(&preview.staged, STAGED_NAMED)));
    }
    let overlapping = !preview.overlap.is_empty();
    if preview.incoming_count > 0 && preview.uncommitted > 0 && (block.is_none() || overlapping) {
        let tone = if overlapping { RowTone::Warn } else { RowTone::Ok };
        rows.push(MergeRow::new(tone, overlap_text(preview)).note(named(&preview.overlap, OVERLAP_NAMED)));
    }
    if preview.incoming_count > 0 {
        let hashes: Vec<&str> = preview.incoming.iter().map(|hash| short_hash(hash)).collect();
        let title = tlnf!("{count} commit comes in", "{count} commits come in", preview.incoming_count);
        rows.push(MergeRow::new(RowTone::Plain, title).icon("dot").note(hashes.join(" ")));
    }
    rows
}

fn named(paths: &[String], shown: usize) -> String {
    paths.iter().take(shown).map(String::as_str).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview() -> MergePreview {
        MergePreview {
            supported: true,
            base: "HEAD".into(),
            target: "feature/x".into(),
            conflicts: vec![],
            error: None,
            incoming: vec!["0123456789abcdef".into(), "fedcba9876543210".into()],
            incoming_count: 2,
            files: 3,
            additions: 7,
            deletions: 1,
            fast_forward: false,
            overlap: vec![],
            staged: vec![],
            uncommitted: 0,
        }
    }

    fn shape(rows: &[MergeRow]) -> Vec<(&'static str, &str)> {
        rows.iter().map(|row| (row.tone.name(), row.title.as_str())).collect()
    }

    #[test]
    fn a_trial_that_is_still_running_shows_one_busy_row_and_keeps_the_button_off() {
        let rows = merge_rows(MergeState::Reading, MergeMode::FastForward);
        assert_eq!(shape(&rows), [("busy", "Checking what the merge would do…")]);
        assert!(merge_blocked(MergeState::Reading, MergeMode::FastForward));
        assert_eq!(merge_subtitle(MergeState::Reading).text, "Checking what the merge would do…");
    }

    #[test]
    fn a_trial_that_failed_says_so_and_still_lets_git_answer() {
        let state = MergeState::Failed("bad revision");
        assert_eq!(shape(&merge_rows(state, MergeMode::FastForward)), [("warn", "bad revision")]);
        assert!(!merge_blocked(state, MergeMode::FastForward));
        assert_eq!(merge_subtitle(state).text, "");
    }

    #[test]
    fn a_clean_merge_says_no_conflicts_and_lists_the_commits_by_their_short_hash() {
        let preview = preview();
        let rows = merge_rows(MergeState::Ready(&preview), MergeMode::FastForward);
        assert_eq!(shape(&rows), [("ok", "No conflicts"), ("plain", "2 commits come in")]);
        assert_eq!(rows[0].note, "checked just now");
        assert_eq!((rows[1].icon, rows[1].note.as_str()), (Some("dot"), "0123456 fedcba9"));
        let subtitle = merge_subtitle(MergeState::Ready(&preview));
        assert_eq!((subtitle.text.as_str(), subtitle.lines), ("2 commits come in · 3 files change", Some((7, 1))));
        assert!(!merge_blocked(MergeState::Ready(&preview), MergeMode::FastForward));
    }

    #[test]
    fn a_fast_forward_says_there_is_nothing_to_resolve() {
        let preview =
            MergePreview { fast_forward: true, incoming_count: 1, incoming: vec!["0123456789".into()], ..preview() };
        let rows = merge_rows(MergeState::Ready(&preview), MergeMode::FastForward);
        assert_eq!(shape(&rows)[0], ("ok", "Can be fast-forwarded, nothing to resolve"));
        assert_eq!(rows[1].title, "1 commit comes in");
    }

    #[test]
    fn conflicts_name_eight_files_and_count_the_rest() {
        let paths: Vec<String> = (1..=11).map(|n| format!("f{n}.txt")).collect();
        let preview = MergePreview { conflicts: paths, ..preview() };
        let rows = merge_rows(MergeState::Ready(&preview), MergeMode::FastForward);
        assert_eq!(rows.len(), 1 + 8 + 1 + 1, "title, eight files, the rest, the commits");
        assert_eq!(shape(&rows)[0], ("warn", "11 files would conflict"));
        assert!(rows[1..9].iter().all(|row| row.mono && row.icon == Some("file") && row.tone == RowTone::Plain));
        assert_eq!((rows[9].icon, rows[9].title.as_str()), (Some("more"), "and 3 more"));
        let one = MergePreview { conflicts: vec!["a.txt".into()], ..preview };
        assert_eq!(
            shape(&merge_rows(MergeState::Ready(&one), MergeMode::FastForward))[0],
            ("warn", "1 file would conflict")
        );
    }

    #[test]
    fn staged_changes_block_a_merge_commit_and_name_the_first_two_files() {
        let preview = MergePreview { staged: vec!["a".into(), "b".into(), "c".into()], ..preview() };
        let state = MergeState::Ready(&preview);
        let rows = merge_rows(state, MergeMode::FastForward);
        assert_eq!(rows[1].tone, RowTone::Warn);
        assert_eq!(rows[1].title, "3 staged changes block a merge commit. Commit, stash or unstage them first.");
        assert_eq!(rows[1].note, "a b");
        assert!(merge_blocked(state, MergeMode::FastForward));
        let forward = MergePreview { fast_forward: true, ..preview };
        let state = MergeState::Ready(&forward);
        assert!(!merge_blocked(state, MergeMode::FastForward), "a fast-forward makes no commit");
        assert!(merge_blocked(state, MergeMode::NoFastForward), "unless a merge commit is asked for");
    }

    #[test]
    fn the_overlap_row_shows_when_uncommitted_work_exists_and_hides_behind_a_block_unless_it_overlaps() {
        let loose = MergePreview { uncommitted: 2, ..preview() };
        let rows = merge_rows(MergeState::Ready(&loose), MergeMode::FastForward);
        assert_eq!(
            (rows[1].tone, rows[1].title.as_str()),
            (RowTone::Ok, "Your 2 uncommitted changes do not overlap with this merge")
        );
        let overlapping =
            MergePreview { uncommitted: 5, overlap: vec!["a".into(), "b".into(), "c".into(), "d".into()], ..preview() };
        let rows = merge_rows(MergeState::Ready(&overlapping), MergeMode::FastForward);
        assert_eq!(rows[1].tone, RowTone::Warn);
        assert_eq!(rows[1].note, "a b c");
        let blocked = MergePreview { uncommitted: 2, staged: vec!["x".into()], ..preview() };
        let rows = merge_rows(MergeState::Ready(&blocked), MergeMode::FastForward);
        assert!(rows.iter().all(|row| !row.title.contains("overlap")), "{:?}", shape(&rows));
        let both = MergePreview { uncommitted: 2, staged: vec!["x".into()], overlap: vec!["x".into()], ..preview() };
        let rows = merge_rows(MergeState::Ready(&both), MergeMode::FastForward);
        assert!(
            rows.iter()
                .any(|row| row.tone == RowTone::Warn && row.title.contains("is in files this merge also changes"))
        );
        let nothing = MergePreview { uncommitted: 0, ..preview() };
        let rows = merge_rows(MergeState::Ready(&nothing), MergeMode::FastForward);
        assert!(rows.iter().all(|row| !row.title.contains("uncommitted")));
    }

    #[test]
    fn nothing_to_merge_and_a_merge_git_cannot_try_each_keep_the_button_off_or_on_as_macos_does() {
        let same = MergePreview { incoming_count: 0, incoming: vec![], files: 0, ..preview() };
        let state = MergeState::Ready(&same);
        assert!(merge_blocked(state, MergeMode::FastForward));
        assert_eq!(merge_subtitle(state).text, "Already up to date. Nothing to merge.");
        assert!(merge_rows(state, MergeMode::FastForward).is_empty());

        let old = MergePreview { supported: false, ..preview() };
        let state = MergeState::Ready(&old);
        assert_eq!(
            shape(&merge_rows(state, MergeMode::FastForward)),
            [("warn", "This version of git cannot preview a merge. You can still merge.")]
        );
        assert!(!merge_blocked(state, MergeMode::FastForward));
        assert_eq!(merge_subtitle(state).lines, None);

        let refused = MergePreview { error: Some("refusing to merge unrelated histories".into()), ..preview() };
        let state = MergeState::Ready(&refused);
        assert_eq!(
            shape(&merge_rows(state, MergeMode::FastForward)),
            [("warn", "refusing to merge unrelated histories")]
        );
        assert_eq!(merge_subtitle(state).text, "");
    }
}

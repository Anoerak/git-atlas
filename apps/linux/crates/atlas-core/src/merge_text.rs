//! The words of the merge dialog: what comes in, the conflict line, the label of the button and the two notes about uncommitted work.
//! Port of merge-dialog-text.swift, which follows core/merge/text.ts of the extension.

use crate::compare_model::MergePreview;
use crate::ref_actions::MergeMode;
use crate::text::tl;
use crate::{tlf, tlnf};

/// "4 commits come in · 5 files change"; the line counts are drawn apart, in colour.
pub fn incoming_summary(preview: &MergePreview) -> String {
    if preview.incoming_count == 0 {
        return tl("Already up to date. Nothing to merge.");
    }
    tlf!(
        "{commits} · {files}",
        commits = tlnf!("{count} commit comes in", "{count} commits come in", preview.incoming_count),
        files = tlnf!("{count} file changes", "{count} files change", preview.files)
    )
}

pub fn merge_conflict_title(count: usize) -> String {
    tlnf!("{count} file would conflict", "{count} files would conflict", count)
}

pub fn merge_confirm_label(preview: Option<&MergePreview>) -> String {
    match preview.map_or(0, |preview| preview.conflicts.len()) {
        0 => tl("Merge"),
        count => tlnf!("Merge, then resolve {count} conflict", "Merge, then resolve {count} conflicts", count),
    }
}

/// Says whether the uncommitted changes sit in files that the merge also changes.
pub fn overlap_text(preview: &MergePreview) -> String {
    let (uncommitted, overlap) = (preview.uncommitted, preview.overlap.len());
    if overlap == 0 {
        return tlnf!(
            "Your {count} uncommitted change does not overlap with this merge",
            "Your {count} uncommitted changes do not overlap with this merge",
            uncommitted
        );
    }
    tlnf!(
        "{count} of your {changes} is in files this merge also changes",
        "{count} of your {changes} are in files this merge also changes",
        overlap,
        changes = tlnf!("{count} uncommitted change", "{count} uncommitted changes", uncommitted)
    )
}

/// A merge commit cannot start while anything is staged, even in unrelated files; a fast-forward only minds the files it changes.
pub fn staged_block(preview: &MergePreview, mode: MergeMode) -> Option<String> {
    let count = preview.staged.len();
    let makes_commit = !preview.fast_forward || mode == MergeMode::NoFastForward;
    if !makes_commit || count == 0 || preview.incoming_count == 0 || preview.error.is_some() {
        return None;
    }
    Some(tlnf!(
        "{count} staged change blocks a merge commit. Commit, stash or unstage it first.",
        "{count} staged changes block a merge commit. Commit, stash or unstage them first.",
        count
    ))
}

pub fn fast_forward_hint(preview: Option<&MergePreview>) -> String {
    match preview {
        None => "git merge".to_string(),
        Some(preview) if preview.fast_forward => tl("The branch can fast-forward, so no merge commit is created."),
        Some(_) => tl("Both branches have new commits, so a merge commit is created anyway."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview() -> MergePreview {
        MergePreview {
            supported: true,
            base: "main".into(),
            target: "feature/x".into(),
            conflicts: vec![],
            error: None,
            incoming: vec![],
            incoming_count: 4,
            files: 5,
            additions: 10,
            deletions: 2,
            fast_forward: false,
            overlap: vec![],
            staged: vec![],
            uncommitted: 0,
        }
    }

    #[test]
    fn the_summary_counts_commits_and_files_with_the_right_verbs() {
        assert_eq!(incoming_summary(&preview()), "4 commits come in · 5 files change");
        assert_eq!(
            incoming_summary(&MergePreview { incoming_count: 1, files: 1, ..preview() }),
            "1 commit comes in · 1 file changes"
        );
        assert_eq!(
            incoming_summary(&MergePreview { incoming_count: 0, ..preview() }),
            "Already up to date. Nothing to merge."
        );
    }

    #[test]
    fn the_button_names_the_conflicts_and_the_title_counts_the_files() {
        assert_eq!(merge_confirm_label(None), "Merge");
        assert_eq!(merge_confirm_label(Some(&preview())), "Merge");
        let one = MergePreview { conflicts: vec!["a.txt".into()], ..preview() };
        assert_eq!(merge_confirm_label(Some(&one)), "Merge, then resolve 1 conflict");
        let two = MergePreview { conflicts: vec!["a".into(), "b".into()], ..preview() };
        assert_eq!(merge_confirm_label(Some(&two)), "Merge, then resolve 2 conflicts");
        assert_eq!(merge_conflict_title(1), "1 file would conflict");
        assert_eq!(merge_conflict_title(7), "7 files would conflict");
    }

    #[test]
    fn the_overlap_note_agrees_with_both_counts() {
        let none = MergePreview { uncommitted: 1, ..preview() };
        assert_eq!(overlap_text(&none), "Your 1 uncommitted change does not overlap with this merge");
        assert_eq!(
            overlap_text(&MergePreview { uncommitted: 0, ..preview() }),
            "Your 0 uncommitted changes do not overlap with this merge"
        );
        let one = MergePreview { uncommitted: 3, overlap: vec!["a".into()], ..preview() };
        assert_eq!(overlap_text(&one), "1 of your 3 uncommitted changes is in files this merge also changes");
        let two = MergePreview { uncommitted: 5, overlap: vec!["a".into(), "b".into()], ..preview() };
        assert_eq!(overlap_text(&two), "2 of your 5 uncommitted changes are in files this merge also changes");
    }

    #[test]
    fn staged_files_block_a_merge_commit_but_a_fast_forward_only_minds_its_own_files() {
        let staged = MergePreview { staged: vec!["x".into(), "y".into()], ..preview() };
        assert_eq!(
            staged_block(&staged, MergeMode::FastForward).as_deref(),
            Some("2 staged changes block a merge commit. Commit, stash or unstage them first.")
        );
        let one = MergePreview { staged: vec!["x".into()], ..preview() };
        assert_eq!(
            staged_block(&one, MergeMode::FastForward).as_deref(),
            Some("1 staged change blocks a merge commit. Commit, stash or unstage it first.")
        );
        let forward = MergePreview { fast_forward: true, ..staged.clone() };
        assert_eq!(staged_block(&forward, MergeMode::FastForward), None);
        assert!(staged_block(&forward, MergeMode::NoFastForward).is_some());
        assert_eq!(staged_block(&MergePreview { incoming_count: 0, ..staged.clone() }, MergeMode::FastForward), None);
        assert_eq!(
            staged_block(&MergePreview { error: Some("unrelated".into()), ..staged }, MergeMode::FastForward),
            None
        );
    }

    #[test]
    fn the_hint_says_whether_a_merge_commit_is_made() {
        assert_eq!(fast_forward_hint(None), "git merge");
        assert_eq!(
            fast_forward_hint(Some(&MergePreview { fast_forward: true, ..preview() })),
            "The branch can fast-forward, so no merge commit is created."
        );
        assert_eq!(
            fast_forward_hint(Some(&preview())),
            "Both branches have new commits, so a merge commit is created anyway."
        );
    }
}

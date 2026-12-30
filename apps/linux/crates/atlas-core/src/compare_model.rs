//! Port of compare-models.swift and merge-text.swift: what Compare shows about two refs, and what a merge of one into the other would
//! do, worked out without touching the repository.

use crate::commit::CommitRecord;
use crate::status::FileChange;
use crate::text::{n_, tl};
use crate::{tlf, tlnf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareMode {
    Tips,
    MergeBase,
    WorkingTree,
}

impl CompareMode {
    pub const ALL: [CompareMode; 3] = [Self::Tips, Self::MergeBase, Self::WorkingTree];

    pub fn label(self) -> &'static str {
        match self {
            Self::Tips => n_("Tips"),
            Self::MergeBase => n_("Since split"),
            Self::WorkingTree => n_("Working tree"),
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Self::Tips => n_("The files that differ between the two refs as they are now."),
            Self::MergeBase => n_("What the branch changed since it split from the base (git diff base...branch)."),
            Self::WorkingTree => n_("The base against your working tree, with your uncommitted changes."),
        }
    }

    /// The word the settings file and the session use for it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Tips => "tips",
            Self::MergeBase => "merge-base",
            Self::WorkingTree => "working-tree",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.key() == key)
    }
}

/// The arguments `git diff` takes for the files of a comparison.
pub fn diff_revisions(base: &str, target: &str, mode: CompareMode) -> Vec<String> {
    match mode {
        CompareMode::WorkingTree => vec![base.to_string()],
        CompareMode::MergeBase => vec![format!("{base}...{target}")],
        CompareMode::Tips => vec![base.to_string(), target.to_string()],
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareData {
    pub base: String,
    pub target: String,
    /// The commits the two names stood for when this was read.
    pub base_hash: String,
    pub target_hash: String,
    pub mode: CompareMode,
    pub merge_base: Option<String>,
    pub only_in_target: Vec<CommitRecord>,
    pub only_in_base: Vec<CommitRecord>,
    pub target_count: usize,
    pub base_count: usize,
    pub files: Vec<FileChange>,
    pub additions: u32,
    pub deletions: u32,
}

impl CompareData {
    /// The two sides of the diff of a file, as hashes: the working tree is the second side of None.
    pub fn range(&self) -> Option<(String, Option<String>)> {
        match self.mode {
            CompareMode::Tips => Some((self.base_hash.clone(), Some(self.target_hash.clone()))),
            CompareMode::MergeBase => self.merge_base.clone().map(|base| (base, Some(self.target_hash.clone()))),
            CompareMode::WorkingTree => Some((self.base_hash.clone(), None)),
        }
    }
}

/// What merging `target` into `base` would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergePreview {
    /// False when git is older than 2.38, which has no `merge-tree --write-tree`.
    pub supported: bool,
    pub base: String,
    pub target: String,
    pub conflicts: Vec<String>,
    /// Why the preview could not be worked out, such as unrelated histories.
    pub error: Option<String>,
    /// Commits that come in, newest first; `incoming_count` can be larger than the list.
    pub incoming: Vec<String>,
    pub incoming_count: usize,
    pub files: usize,
    pub additions: u32,
    pub deletions: u32,
    /// The base is an ancestor of the target, so the merge can fast-forward.
    pub fast_forward: bool,
    /// Uncommitted files that the merge would also change.
    pub overlap: Vec<String>,
    /// Paths with staged changes: git will not create a merge commit while the index differs from HEAD.
    pub staged: Vec<String>,
    pub uncommitted: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeBanner {
    pub warns: bool,
    pub title: String,
    pub text: String,
}

/// The banner of Compare, which looks at the merge of the compared branch into the base; nothing when there is nothing to say.
pub fn merge_banner(preview: &MergePreview) -> Option<MergeBanner> {
    let (base, target) = (&preview.base, &preview.target);
    if let Some(error) = &preview.error {
        return Some(MergeBanner { warns: true, title: tl("Cannot be merged"), text: error.clone() });
    }
    if !preview.supported || preview.incoming_count == 0 {
        return None;
    }
    let checked = tl("Checked with git merge-tree, nothing was changed.");
    if !preview.conflicts.is_empty() {
        return Some(MergeBanner {
            warns: true,
            title: tlnf!("Would conflict in {count} file", "Would conflict in {count} files", preview.conflicts.len()),
            text: format!(
                "{} {checked}",
                tlf!("Merging {target} into {base} would stop on conflicts.", target = target, base = base)
            ),
        });
    }
    let size = tlf!(
        "{commits}, {files}",
        commits = tlnf!("{count} commit", "{count} commits", preview.incoming_count),
        files = tlnf!("{count} file", "{count} files", preview.files)
    );
    Some(MergeBanner {
        warns: false,
        title: tl("Merges cleanly"),
        text: format!(
            "{} {checked}",
            tlf!("Merging {target} into {base} has no conflicts: {size}.", target = target, base = base, size = size)
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview() -> MergePreview {
        MergePreview {
            supported: true,
            base: "main".into(),
            target: "topic".into(),
            conflicts: vec![],
            error: None,
            incoming: vec![],
            incoming_count: 2,
            files: 1,
            additions: 3,
            deletions: 1,
            fast_forward: false,
            overlap: vec![],
            staged: vec![],
            uncommitted: 0,
        }
    }

    #[test]
    fn the_files_of_a_comparison_are_asked_for_the_way_each_mode_says() {
        assert_eq!(diff_revisions("a", "b", CompareMode::Tips), ["a", "b"]);
        assert_eq!(diff_revisions("a", "b", CompareMode::MergeBase), ["a...b"]);
        assert_eq!(diff_revisions("a", "b", CompareMode::WorkingTree), ["a"]);
        assert_eq!(CompareMode::ALL.map(|mode| CompareMode::from_key(mode.key())), CompareMode::ALL.map(Some));
        assert_eq!(CompareMode::from_key("other"), None);
    }

    #[test]
    fn the_banner_says_what_a_merge_would_do_and_nothing_when_nothing_comes_in() {
        let clean = merge_banner(&preview()).unwrap();
        assert_eq!((clean.warns, clean.title.as_str()), (false, "Merges cleanly"));
        assert_eq!(
            clean.text,
            "Merging topic into main has no conflicts: 2 commits, 1 file. Checked with git merge-tree, nothing was changed."
        );
        let conflicting = MergePreview { conflicts: vec!["a.txt".into(), "b.txt".into()], ..preview() };
        let banner = merge_banner(&conflicting).unwrap();
        assert_eq!((banner.warns, banner.title.as_str()), (true, "Would conflict in 2 files"));
        assert_eq!(merge_banner(&MergePreview { incoming_count: 0, ..preview() }), None);
        assert_eq!(merge_banner(&MergePreview { supported: false, ..preview() }), None);
        let failed =
            merge_banner(&MergePreview { error: Some("refusing to merge unrelated histories".into()), ..preview() })
                .unwrap();
        assert_eq!(
            (failed.warns, failed.title.as_str(), failed.text.as_str()),
            (true, "Cannot be merged", "refusing to merge unrelated histories")
        );
    }
}

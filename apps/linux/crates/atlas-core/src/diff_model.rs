// Port of diff-models.swift: one file's diff as hunks of lines, and which two sides of a file are compared.

use crate::status::{FileChange, ParsedStatus};
use crate::text::n_;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
    Note,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_number: Option<u32>,
    pub new_number: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    // The `@@ -a,b +c,d @@` line, or a short description for a file read from the working tree.
    pub header: String,
    // The function or heading git names after the range.
    pub section: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old_path: Option<String>,
    pub hunks: Vec<DiffHunk>,
    pub binary: bool,
    // Why there is nothing to show, when there is nothing.
    pub note: Option<String>,
    pub additions: u32,
    pub deletions: u32,
    // The file has more lines than the panel draws.
    pub truncated: bool,
}

impl FileDiff {
    pub fn new(path: impl Into<String>, old_path: Option<String>) -> Self {
        Self {
            path: path.into(),
            old_path,
            hunks: Vec::new(),
            binary: false,
            note: None,
            additions: 0,
            deletions: 0,
            truncated: false,
        }
    }
}

/// Where a changed file was listed, so the two sides of its diff are the ones the VS Code extension compares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffTarget {
    Staged(FileChange),
    Unstaged(FileChange),
    Untracked(FileChange),
    Conflicted(FileChange),
    /// A file of a commit against its first parent, or against the empty tree when `parent` is None.
    Commit {
        hash: String,
        parent: Option<String>,
        file: FileChange,
    },
    /// A file of something git here cannot read, such as a pull request on a host, whose patch comes from the host. `origin` is what the
    /// header of the panel names it by.
    Remote {
        origin: String,
        file: FileChange,
    },
    /// A file between two commits that a comparison names, or between `base` and the working tree when `head` is None. Both are hashes.
    Range {
        base: String,
        head: Option<String>,
        file: FileChange,
    },
}

/// The four lists of the Changes page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeGroup {
    Conflicted,
    Staged,
    Changed,
    Untracked,
}

impl ChangeGroup {
    pub const ALL: [ChangeGroup; 4] = [Self::Conflicted, Self::Staged, Self::Changed, Self::Untracked];

    pub fn title(self) -> &'static str {
        match self {
            Self::Conflicted => n_("Conflicts"),
            Self::Staged => n_("Staged"),
            Self::Changed => n_("Changes"),
            Self::Untracked => n_("Untracked"),
        }
    }

    pub fn files(self, status: &ParsedStatus) -> &[FileChange] {
        match self {
            Self::Conflicted => &status.conflicted,
            Self::Staged => &status.staged,
            Self::Changed => &status.changed,
            Self::Untracked => &status.untracked,
        }
    }

    pub fn target(self, file: FileChange) -> DiffTarget {
        match self {
            Self::Conflicted => DiffTarget::Conflicted(file),
            Self::Staged => DiffTarget::Staged(file),
            Self::Changed => DiffTarget::Unstaged(file),
            Self::Untracked => DiffTarget::Untracked(file),
        }
    }
}

impl DiffTarget {
    pub fn file(&self) -> &FileChange {
        match self {
            Self::Staged(file)
            | Self::Unstaged(file)
            | Self::Untracked(file)
            | Self::Conflicted(file)
            | Self::Commit { file, .. }
            | Self::Remote { file, .. }
            | Self::Range { file, .. } => file,
        }
    }

    /// Whether two targets are the same file shown the same way: in the same list of the working tree, in the same commit, or of the same remote thing.
    pub fn same_file(&self, other: &DiffTarget) -> bool {
        let same_path = self.file().path == other.file().path;
        match (self, other) {
            (Self::Commit { hash: a, .. }, Self::Commit { hash: b, .. }) => a == b && same_path,
            (Self::Remote { origin: a, .. }, Self::Remote { origin: b, .. }) => a == b && same_path,
            (Self::Range { base: a, head: x, .. }, Self::Range { base: b, head: y, .. }) => {
                a == b && x == y && same_path
            }
            _ => self.group().is_some() && self.group() == other.group() && same_path,
        }
    }

    /// The list of the Changes page the file is in. None for a file of a commit or of a remote thing, which is in no list of the working tree.
    pub fn group(&self) -> Option<ChangeGroup> {
        match self {
            Self::Conflicted(_) => Some(ChangeGroup::Conflicted),
            Self::Staged(_) => Some(ChangeGroup::Staged),
            Self::Unstaged(_) => Some(ChangeGroup::Changed),
            Self::Untracked(_) => Some(ChangeGroup::Untracked),
            Self::Commit { .. } | Self::Remote { .. } | Self::Range { .. } => None,
        }
    }
}

/// After a read of the status, a diff stays on its file: in the same group while the file is in it, in another group after a stage or
/// an unstage, and gone (None) once the file has no change left.
pub fn refresh_target(status: &ParsedStatus, current: &DiffTarget) -> Option<DiffTarget> {
    // A commit or a pull request does not change under a status read.
    if matches!(current, DiffTarget::Commit { .. } | DiffTarget::Remote { .. } | DiffTarget::Range { .. }) {
        return Some(current.clone());
    }
    let path = &current.file().path;
    let found: Vec<DiffTarget> = ChangeGroup::ALL
        .iter()
        .filter_map(|group| {
            group.files(status).iter().find(|file| &file.path == path).map(|file| group.target(file.clone()))
        })
        .collect();
    found.iter().find(|target| target.group() == current.group()).or(found.first()).cloned()
}

/// How many files the Changes page lists. A file that is staged and changed again counts in both lists.
pub fn change_count(status: &ParsedStatus) -> usize {
    ChangeGroup::ALL.iter().map(|group| group.files(status).len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::ChangeStatus;

    fn file(path: &str) -> FileChange {
        FileChange { path: path.into(), old_path: None, status: ChangeStatus::M, additions: None, deletions: None }
    }

    fn status(staged: &[&str], changed: &[&str], untracked: &[&str]) -> ParsedStatus {
        let list = |names: &[&str]| names.iter().map(|name| file(name)).collect();
        ParsedStatus {
            staged: list(staged),
            changed: list(changed),
            untracked: list(untracked),
            ..ParsedStatus::default()
        }
    }

    #[test]
    fn a_diff_stays_in_its_group_while_the_file_is_in_it() {
        let both = status(&["a"], &["a"], &[]);
        assert_eq!(refresh_target(&both, &DiffTarget::Staged(file("a"))), Some(DiffTarget::Staged(file("a"))));
        assert_eq!(refresh_target(&both, &DiffTarget::Unstaged(file("a"))), Some(DiffTarget::Unstaged(file("a"))));
    }

    #[test]
    fn a_staged_file_moves_the_diff_to_the_group_it_is_in_now() {
        let moved = status(&["a"], &[], &[]);
        assert_eq!(refresh_target(&moved, &DiffTarget::Unstaged(file("a"))), Some(DiffTarget::Staged(file("a"))));
        let back = status(&[], &[], &["a"]);
        assert_eq!(refresh_target(&back, &DiffTarget::Staged(file("a"))), Some(DiffTarget::Untracked(file("a"))));
    }

    #[test]
    fn a_file_without_a_change_left_closes_the_diff_and_the_first_group_wins_among_others() {
        assert_eq!(refresh_target(&status(&["b"], &[], &[]), &DiffTarget::Unstaged(file("a"))), None);
        let two = status(&["a"], &["a"], &[]);
        assert_eq!(refresh_target(&two, &DiffTarget::Untracked(file("a"))), Some(DiffTarget::Staged(file("a"))));
    }

    #[test]
    fn the_new_listing_of_the_file_replaces_the_old_one() {
        let mut now = status(&[], &["a"], &[]);
        now.changed[0].additions = Some(7);
        let next = refresh_target(&now, &DiffTarget::Unstaged(file("a"))).unwrap();
        assert_eq!(next.file().additions, Some(7));
    }

    #[test]
    fn a_commit_file_stays_as_it_is_under_a_status_read_and_belongs_to_no_list() {
        let target = DiffTarget::Commit { hash: "abc".into(), parent: None, file: file("a") };
        assert_eq!(refresh_target(&status(&["a"], &["a"], &[]), &target), Some(target.clone()));
        assert_eq!(refresh_target(&ParsedStatus::default(), &target), Some(target.clone()));
        assert_eq!(target.group(), None);
    }

    #[test]
    fn the_same_file_is_told_by_its_list_in_the_working_tree_and_by_its_commit_in_history() {
        let commit = |hash: &str, path: &str| DiffTarget::Commit { hash: hash.into(), parent: None, file: file(path) };
        assert!(DiffTarget::Staged(file("a")).same_file(&DiffTarget::Staged(file("a"))));
        assert!(!DiffTarget::Staged(file("a")).same_file(&DiffTarget::Unstaged(file("a"))));
        assert!(!DiffTarget::Staged(file("a")).same_file(&DiffTarget::Staged(file("b"))));
        assert!(commit("1", "a").same_file(&commit("1", "a")));
        assert!(!commit("1", "a").same_file(&commit("2", "a")), "the same path in another commit is another diff");
        assert!(!commit("1", "a").same_file(&commit("1", "b")));
        assert!(!commit("1", "a").same_file(&DiffTarget::Staged(file("a"))));
        assert!(!DiffTarget::Staged(file("a")).same_file(&commit("1", "a")));
        let remote = |origin: &str, path: &str| DiffTarget::Remote { origin: origin.into(), file: file(path) };
        assert!(remote("Pull request #4", "a").same_file(&remote("Pull request #4", "a")));
        assert!(!remote("Pull request #4", "a").same_file(&remote("Pull request #5", "a")));
        assert!(!remote("Pull request #4", "a").same_file(&remote("Pull request #4", "b")));
        assert!(!remote("Pull request #4", "a").same_file(&DiffTarget::Staged(file("a"))));
        assert!(!remote("1", "a").same_file(&commit("1", "a")));
        assert_eq!(remote("Pull request #4", "a").group(), None);
    }

    #[test]
    fn the_count_adds_the_four_lists() {
        assert_eq!(change_count(&status(&["a"], &["a", "b"], &["c"])), 4);
        assert_eq!(change_count(&ParsedStatus::default()), 0);
    }
}

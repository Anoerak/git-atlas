// Port of read-operation.swift.

use std::path::PathBuf;

use crate::git::Git;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

impl OperationKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
        }
    }
}

const MARKERS: [(OperationKind, &str); 5] = [
    (OperationKind::Rebase, "rebase-merge"),
    (OperationKind::Rebase, "rebase-apply"),
    (OperationKind::Merge, "MERGE_HEAD"),
    (OperationKind::CherryPick, "CHERRY_PICK_HEAD"),
    (OperationKind::Revert, "REVERT_HEAD"),
];

pub fn absolute_git_dir(git: &Git) -> Option<PathBuf> {
    let dir = git.probe(&["rev-parse", "--absolute-git-dir"])?;
    let dir = dir.trim();
    (!dir.is_empty()).then(|| PathBuf::from(dir))
}

/// Which operation git stopped in, from the marker files it keeps in the repository.
pub fn read_operation(git: &Git) -> Option<OperationKind> {
    let dir = absolute_git_dir(git)?;
    MARKERS.iter().find(|(_, marker)| dir.join(marker).exists()).map(|(kind, _)| *kind)
}

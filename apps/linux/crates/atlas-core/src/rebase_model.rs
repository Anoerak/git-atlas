//! The types of the interactive rebase. Port of rebase-models.swift and of the first part of rebase-plan.swift.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RebaseAction {
    Pick,
    Reword,
    Edit,
    Squash,
    Fixup,
    Drop,
}

impl RebaseAction {
    pub const ALL: [Self; 6] = [Self::Pick, Self::Reword, Self::Edit, Self::Squash, Self::Fixup, Self::Drop];

    /// The word git's todo list uses for it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Reword => "reword",
            Self::Edit => "edit",
            Self::Squash => "squash",
            Self::Fixup => "fixup",
            Self::Drop => "drop",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }

    /// Squash and fixup melt into the commit below them.
    pub fn melts(self) -> bool {
        matches!(self, Self::Squash | Self::Fixup)
    }
}

/// `Merge` is a merge commit and `Upstream` one whose change the base already has under another hash; git replays neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebaseKind {
    Pick,
    Merge,
    Upstream,
}

impl RebaseKind {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "pick" => Some(Self::Pick),
            "merge" => Some(Self::Merge),
            "upstream" => Some(Self::Upstream),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseCommit {
    pub hash: String,
    pub subject: String,
    pub body: String,
    pub author_name: String,
    pub author_email: String,
    pub author_time: i64,
    pub avatar: String,
    pub kind: RebaseKind,
    /// The branch's upstream already has it, so changing it means a force push.
    pub pushed: bool,
    pub files: u32,
    pub additions: u32,
    pub deletions: u32,
}

pub type CommitIndex = HashMap<String, RebaseCommit>;

pub fn index_commits(commits: &[RebaseCommit]) -> CommitIndex {
    commits.iter().map(|commit| (commit.hash.clone(), commit.clone())).collect()
}

pub fn message_of(commit: &RebaseCommit) -> String {
    if commit.body.is_empty() { commit.subject.clone() } else { format!("{}\n\n{}", commit.subject, commit.body) }
}

/// One line of the todo, in the order git replays them (oldest first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub hash: String,
    pub action: RebaseAction,
    /// The whole message when the user edited it, else None and git keeps the original.
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebaseOptions {
    pub autostash: bool,
    pub backup: bool,
}

impl Default for RebaseOptions {
    fn default() -> Self {
        Self { autostash: true, backup: true }
    }
}

/// The editor handles this many commits above the base.
pub const MAX_REBASE_COMMITS: usize = 300;

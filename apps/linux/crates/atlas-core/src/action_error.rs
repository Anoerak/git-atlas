// Port of ActionRefused and of how the macOS model turns an error into what the person is shown.

use std::fmt;

use crate::git_error::{Failure, GitError};

/// Why a write action did not happen: a reason the person can fix, or git's own refusal.
#[derive(Debug)]
pub enum ActionError {
    Refused(String),
    Git(GitError),
}

impl ActionError {
    pub fn refused(message: impl Into<String>) -> Self {
        Self::Refused(message.into())
    }

    pub fn message(&self) -> String {
        match self {
            Self::Refused(message) => message.clone(),
            Self::Git(error) => error.message(),
        }
    }

    /// What git and its hooks printed, when that is more than the one line of the message.
    pub fn output(&self) -> Option<String> {
        match self {
            Self::Refused(_) => None,
            Self::Git(error) => Some(error.output()).filter(|text| text.contains('\n')),
        }
    }

    /// The window was closed while the action ran.
    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Git(error) if error.failure == Failure::Cancelled)
    }
}

impl From<GitError> for ActionError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for ActionError {}

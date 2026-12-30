use std::fmt;

use crate::git_error::GitError;

/// Why a repository could not be watched, in words to show.
#[derive(Debug)]
pub struct WatchError(pub String);

impl fmt::Display for WatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WatchError {}

impl From<GitError> for WatchError {
    fn from(error: GitError) -> Self {
        WatchError(error.message())
    }
}

impl From<notify::Error> for WatchError {
    fn from(error: notify::Error) -> Self {
        WatchError(error.to_string())
    }
}

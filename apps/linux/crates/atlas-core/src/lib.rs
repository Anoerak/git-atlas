//! Git logic for Git Atlas on Linux. No UI in this crate, so it builds and tests on any system with git.

pub mod git;
pub mod read_refs;
pub mod refs;

pub use git::{Git, GitError};
pub use read_refs::{HeadInfo, RefsData, read_refs};
pub use refs::{RefKind, RefRecord};

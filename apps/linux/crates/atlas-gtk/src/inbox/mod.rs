//! The inbox: one process-wide model that reads the notifications and acts on them, and the page a repository window shows with the pull requests.

pub(crate) mod inspect;
pub mod model;
mod page;
mod row_view;
mod rows;
mod status;
mod table;

pub use model::shared;
pub use page::InboxPage;
pub use status::plan;

/// Starts following the account, so that the notifications are read from sign-in on and the page finds them there when it opens.
/// Called before the saved sign-in is restored.
pub fn start() {
    let _ = model::shared();
}

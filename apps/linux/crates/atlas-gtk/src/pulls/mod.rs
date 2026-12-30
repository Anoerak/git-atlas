//! The pull request page: one process-wide model that reads and groups the pull requests, and the page of a repository window that lists them.

pub(crate) mod filter_bar;
pub(crate) mod look;
mod model;
mod pace;
pub use pace::push_landed;
mod page;
pub(crate) mod row_view;
mod rows;
pub(crate) mod status;
mod table;

pub use model::shared;
pub use page::PullsPage;

use crate::open::Ctx;

/// Starts following the account, so that the pull requests are read from sign-in on and the window finds them there when it opens.
/// Called before the saved sign-in is restored.
pub fn start(ctx: &Ctx) {
    let registry = ctx.registry.clone();
    model::shared().set_paths(move || registry.paths());
}

//! The conversation of the pull requests that were looked at, read when one is selected and read again by the refresh button.

use atlas_github::conversation_view::Rendered;
use atlas_github::fetch_pull_conversation::fetch_rendered_conversation;

use crate::pull_cache::{Cache, Config};

pub type Model = Cache<Rendered>;

thread_local! {
    static SHARED: Model = Cache::start(Config {
        fetch: fetch_rendered_conversation,
        max_age: 60,
        keep: usize::MAX,
        missing: "GitHub has no such pull request, or the token cannot see it.",
        failed: "Reading the conversation failed unexpectedly.",
    });
}

/// The conversations of this process. The first call starts following the account.
pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

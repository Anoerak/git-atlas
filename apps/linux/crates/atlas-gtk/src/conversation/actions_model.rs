//! What the signed-in person may do to each pull request that was looked at, read next to its conversation.

use atlas_github::pull_actions::{PullActions, fetch_pull_actions};

use crate::i18n::n_;
use crate::pull_cache::{Cache, Config};

pub type Model = Cache<PullActions>;

thread_local! {
    static SHARED: Model = Cache::start(Config {
        fetch: fetch_pull_actions,
        max_age: 60,
        keep: usize::MAX,
        missing: crate::pull_cache::missing,
        failed: n_("Reading what can be done to the pull request failed unexpectedly."),
    });
}

pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

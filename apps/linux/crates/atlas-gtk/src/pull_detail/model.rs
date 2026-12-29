//! The detail of the pull requests that were looked at, read when a row is selected.

use atlas_github::fetch_pull_detail::fetch_pull_request_detail;
use atlas_github::pull_detail::PullRequestDetail;

use crate::pull_cache::{Cache, Config};
use crate::i18n::n_;

pub type Model = Cache<PullRequestDetail>;
pub type Known = crate::pull_cache::Known<PullRequestDetail>;

thread_local! {
    static SHARED: Model = Cache::start(Config {
        fetch: fetch_pull_request_detail,
        max_age: 30,
        keep: usize::MAX,
        missing: crate::pull_cache::missing,
        failed: n_("Reading the pull request failed unexpectedly."),
    });
}

/// The details of this process. The first call starts following the account.
pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

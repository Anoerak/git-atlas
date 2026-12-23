//! The files of the pull requests that were looked at, with their patches: read when a file is opened and again only when old, since
//! the patches are the heavy part. Only the last few stay in memory.

use atlas_github::fetch_pull_file_patches::fetch_pull_file_patches;
use atlas_github::pull_file_patch::PullFilePatch;

use crate::pull_cache::{Cache, Config};

pub type Model = Cache<Vec<PullFilePatch>>;

thread_local! {
    static SHARED: Model = Cache::start(Config {
        fetch: fetch_pull_file_patches,
        max_age: 600,
        keep: 6,
        missing: "GitHub has no such pull request, or the token cannot see it.",
        failed: "Reading the diff failed unexpectedly.",
    });
}

/// The patches of this process. The first call starts following the account.
pub fn shared() -> Model {
    SHARED.with(Model::clone)
}

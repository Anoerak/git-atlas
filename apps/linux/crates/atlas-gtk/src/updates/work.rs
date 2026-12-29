//! The two jobs that run off the main thread: checking the releases, and fetching the package. Neither installs anything.

use std::path::{Path, PathBuf};

use atlas_github::GitHubError;
use atlas_github::updates::{MAX_PACKAGE_BYTES, Platform, Running, Update, newest_update, refresh_releases};

use super::store;
use crate::github::Link;
use crate::i18n::tr;
use crate::poll::now_secs;

/// The newest package that is newer than the running program and fits this system, or none. The list of releases is asked for with the
/// ETag of the last one, and what came back is kept for the next check.
pub fn check(
    link: &Link,
    platform: &Platform,
    running: &Running,
    edge: bool,
    dir: &Path,
) -> Result<Option<Update>, GitHubError> {
    let client = link.client()?;
    let releases = refresh_releases(&client, store::read_releases(dir).as_ref())?;
    if let Err(error) = store::write_releases(dir, &releases).and_then(|()| store::write_checked(dir, now_secs())) {
        eprintln!("git-atlas: the update check could not be kept: {error}");
    }
    Ok(newest_update(&releases.body, platform, edge, running))
}

/// Asks the API where the file is (with the token, and without following the redirect), fetches it from there with no token, and keeps
/// it only when it is the size GitHub lists and its SHA-256 is the one GitHub gives.
pub fn download(link: &Link, update: &Update, dir: &Path) -> Result<PathBuf, String> {
    let package = &update.package;
    let Some(expected) = &package.sha256 else {
        return Err(tr("GitHub gave no checksum for this file, so it is not fetched."));
    };
    let client = link.client().map_err(|error| error.message())?;
    let address = client.asset_location(&package.api_url).map_err(|error| error.message())?;
    let bytes = client.fetch_plain(&address, MAX_PACKAGE_BYTES.min(package.size)).map_err(|error| error.message())?;
    if bytes.len() as u64 != package.size {
        return Err(tr("The file is not the size GitHub lists for it."));
    }
    if store::sha256_hex(&bytes) != *expected {
        return Err(tr("The file does not match its checksum, so it was thrown away."));
    }
    store::save_package(dir, &package.file, &bytes).map_err(|error| error.to_string())
}

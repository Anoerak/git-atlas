//! Reads the files of one pull request with their patches. Done when a file is opened and not with the inspector: the patches are the heavy part.

use atlas_core::tlf;

use crate::client::Client;
use crate::error::GitHubError;
use crate::hosts::service;
use crate::pull_file_patch::{MAX_PATCH_PAGES, PullFilePatch, map_pull_file_patches};

/// What `Client` says for a missing page of the REST API.
fn not_found() -> String {
    tlf!("{service} returned {status}", service = service(), status = 404)
}

/// `None` when GitHub has no such pull request or this token cannot see it, or when `repo` is not `owner/name`. A page that fails after
/// the first fails the whole read, as on macOS: a file of the missing pages would otherwise be reported as not in the pull request.
pub fn fetch_pull_file_patches(
    client: &Client,
    repo: &str,
    number: i64,
) -> Result<Option<Vec<PullFilePatch>>, GitHubError> {
    if !repo.split_once('/').is_some_and(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/')) {
        return Ok(None);
    }
    let mut files = Vec::new();
    let mut url = Some(client.resolve(&format!("/repos/{repo}/pulls/{number}/files?per_page=100")));
    let mut pages = 0;
    while let Some(page_url) = url.take().filter(|_| pages < MAX_PATCH_PAGES) {
        let page = match client.rest_get(&page_url, None) {
            Ok(page) => page,
            Err(GitHubError::Api(text)) if pages == 0 && text == not_found() => return Ok(None),
            Err(error) => return Err(error),
        };
        files.extend(map_pull_file_patches(&page.body));
        url = page.next;
        pages += 1;
    }
    Ok(Some(files))
}

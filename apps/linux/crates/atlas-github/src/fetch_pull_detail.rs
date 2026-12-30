//! Reads the detail of one pull request: the first query, then the pages of files after it.

use serde_json::json;

use crate::client::Client;
use crate::error::GitHubError;
use crate::json::Lenient;
use crate::pull_detail::{
    DETAIL_DOCUMENT, MAX_FILE_PAGES, MORE_FILES_DOCUMENT, PullRequestDetail, changed_file, map_pull_request_detail,
};

/// `None` when GitHub has no such pull request or this token cannot see it, or when `repo` is not `owner/name`.
/// A page of files after the first that fails leaves a shorter list: the first page already arrived.
pub fn fetch_pull_request_detail(
    client: &Client,
    repo: &str,
    number: i64,
) -> Result<Option<PullRequestDetail>, GitHubError> {
    let Some((owner, name)) =
        repo.split_once('/').filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/'))
    else {
        return Ok(None);
    };
    let variables = json!({"owner": owner, "name": name, "number": number});
    let response = client.graphql(DETAIL_DOCUMENT, variables.clone())?;
    let node = &response.data["repository"]["pullRequest"];
    let Some(mut detail) = map_pull_request_detail(node, repo) else { return Ok(None) };
    let mut page = &node["files"]["pageInfo"];
    let mut pages = 1;
    let mut later;
    while page["hasNextPage"].flag() == Some(true) && pages < MAX_FILE_PAGES {
        let Some(cursor) = page["endCursor"].text() else { break };
        let mut next = variables.clone();
        next["after"] = json!(cursor);
        let Ok(more) = client.graphql(MORE_FILES_DOCUMENT, next) else { break };
        later = more.data["repository"]["pullRequest"]["files"].clone();
        detail.files.extend(later["nodes"].items().iter().filter_map(changed_file));
        page = &later["pageInfo"];
        pages += 1;
    }
    Ok(Some(detail))
}

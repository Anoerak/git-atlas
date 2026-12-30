//! Reads the conversation of one pull request.

use serde_json::json;

use crate::client::Client;
use crate::conversation_view::{Rendered, render};
use crate::error::GitHubError;
use crate::pull_conversation::{CONVERSATION_DOCUMENT, PullConversation, map_pull_conversation};

/// `None` when GitHub has no such pull request or this token cannot see it, or when `repo` is not `owner/name`.
pub fn fetch_pull_conversation(
    client: &Client,
    repo: &str,
    number: i64,
) -> Result<Option<PullConversation>, GitHubError> {
    let Some((owner, name)) =
        repo.split_once('/').filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/'))
    else {
        return Ok(None);
    };
    let response = client.graphql(CONVERSATION_DOCUMENT, json!({"owner": owner, "name": name, "number": number}))?;
    Ok(map_pull_conversation(&response.data["repository"]["pullRequest"], repo))
}

/// The same, with every body read into blocks, for a worker to hand to the window.
pub fn fetch_rendered_conversation(client: &Client, repo: &str, number: i64) -> Result<Option<Rendered>, GitHubError> {
    Ok(fetch_pull_conversation(client, repo, number)?.map(render))
}

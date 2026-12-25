//! What the signed-in person may do to one pull request, and what the choices are: the merge methods the repository allows, its
//! labels, who was asked to review, and which review threads can be resolved. Read apart from the conversation, so a field a server
//! does not know costs the buttons and not the page. Anything that is absent reads as "not allowed", so the buttons stay hidden.

use serde_json::{Value, json};

use crate::client::Client;
use crate::error::GitHubError;
use crate::json::Lenient;
use crate::pull_conversation::PullLabel;
use crate::pull_detail::Lifecycle;
use crate::pull_write::MergeMethod;

pub const ACTIONS_DOCUMENT: &str = r#"
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    mergeCommitAllowed squashMergeAllowed rebaseMergeAllowed autoMergeAllowed deleteBranchOnMerge viewerPermission
    labels(first: 100) { nodes { name color description } }
    pullRequest(number: $number) {
      id state isDraft title body headRefOid viewerCanUpdate viewerCanEnableAutoMerge viewerCanDisableAutoMerge viewerCanMergeAsAdmin
      autoMergeRequest { mergeMethod }
      reviewRequests(first: 30) { nodes { requestedReviewer { __typename ... on User { login } } } }
      reviewThreads(first: 30) { nodes { id viewerCanResolve viewerCanUnresolve } }
    }
  }
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    None,
    Read,
    Triage,
    Write,
    Maintain,
    Admin,
}

impl Permission {
    fn from_graphql(text: Option<&str>) -> Self {
        match text {
            Some("ADMIN") => Self::Admin,
            Some("MAINTAIN") => Self::Maintain,
            Some("WRITE") => Self::Write,
            Some("TRIAGE") => Self::Triage,
            Some("READ") => Self::Read,
            _ => Self::None,
        }
    }

    pub fn can_write(self) -> bool {
        matches!(self, Self::Write | Self::Maintain | Self::Admin)
    }

    pub fn can_triage(self) -> bool {
        self == Self::Triage || self.can_write()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoLabel {
    pub label: PullLabel,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadAccess {
    pub id: String,
    pub can_resolve: bool,
    pub can_unresolve: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullActions {
    pub node_id: String,
    pub lifecycle: Lifecycle,
    pub is_draft: bool,
    /// The title and the description as written, markdown and all, for the editor.
    pub title: String,
    pub body: String,
    pub head_oid: String,
    pub permission: Permission,
    pub can_update: bool,
    pub can_enable_auto_merge: bool,
    pub can_disable_auto_merge: bool,
    pub can_merge_as_admin: bool,
    pub auto_merge: Option<MergeMethod>,
    /// The methods the repository allows, in the order GitHub lists them.
    pub methods: Vec<MergeMethod>,
    pub delete_branch_on_merge: bool,
    pub repo_labels: Vec<RepoLabel>,
    /// Logins asked to review and not yet answered. Teams are not listed.
    pub reviewers: Vec<String>,
    pub threads: Vec<ThreadAccess>,
}

impl PullActions {
    pub fn is_open(&self) -> bool {
        self.lifecycle == Lifecycle::Open
    }

    /// Whether the person may merge, as far as GitHub's answer says; branch rules are GitHub's to refuse.
    pub fn can_merge(&self) -> bool {
        self.is_open() && !self.is_draft && self.permission.can_write() && !self.methods.is_empty()
    }

    pub fn can_edit_labels(&self) -> bool {
        self.permission.can_triage() && self.is_open_or_closed()
    }

    fn is_open_or_closed(&self) -> bool {
        self.lifecycle != Lifecycle::Merged
    }

    pub fn thread(&self, id: &str) -> Option<&ThreadAccess> {
        self.threads.iter().find(|thread| thread.id == id)
    }
}

fn flag(node: &Value, key: &str) -> bool {
    node[key].flag().unwrap_or(false)
}

/// `None` when GitHub gave no pull request or no id for it, which is when nothing can be done to it.
pub fn map_pull_actions(repository: &Value) -> Option<PullActions> {
    let node = &repository["pullRequest"];
    let node_id = node["id"].text().filter(|id| !id.is_empty())?.to_string();
    let lifecycle = match node["state"].text() {
        Some("MERGED") => Lifecycle::Merged,
        Some("CLOSED") => Lifecycle::Closed,
        _ => Lifecycle::Open,
    };
    let methods = [
        (flag(repository, "mergeCommitAllowed"), MergeMethod::Merge),
        (flag(repository, "squashMergeAllowed"), MergeMethod::Squash),
        (flag(repository, "rebaseMergeAllowed"), MergeMethod::Rebase),
    ]
    .into_iter()
    .filter_map(|(allowed, method)| allowed.then_some(method))
    .collect();
    let repo_labels = repository["labels"]["nodes"]
        .items()
        .iter()
        .filter_map(|label| {
            let name = label["name"].text().filter(|name| !name.is_empty())?;
            Some(RepoLabel {
                label: PullLabel { name: name.to_string(), color: label["color"].text().unwrap_or_default().to_string() },
                description: label["description"].text().unwrap_or_default().to_string(),
            })
        })
        .collect();
    let reviewers = node["reviewRequests"]["nodes"]
        .items()
        .iter()
        .filter_map(|request| request["requestedReviewer"]["login"].text().map(str::to_string))
        .collect();
    let threads = node["reviewThreads"]["nodes"]
        .items()
        .iter()
        .filter_map(|thread| {
            Some(ThreadAccess { id: thread["id"].text()?.to_string(), can_resolve: flag(thread, "viewerCanResolve"), can_unresolve: flag(thread, "viewerCanUnresolve") })
        })
        .collect();
    Some(PullActions {
        node_id,
        lifecycle,
        is_draft: flag(node, "isDraft"),
        title: node["title"].text().unwrap_or_default().to_string(),
        body: node["body"].text().unwrap_or_default().to_string(),
        head_oid: node["headRefOid"].text().unwrap_or_default().to_string(),
        permission: Permission::from_graphql(repository["viewerPermission"].text()),
        can_update: flag(node, "viewerCanUpdate"),
        can_enable_auto_merge: flag(node, "viewerCanEnableAutoMerge") && flag(repository, "autoMergeAllowed"),
        can_disable_auto_merge: flag(node, "viewerCanDisableAutoMerge"),
        can_merge_as_admin: flag(node, "viewerCanMergeAsAdmin"),
        auto_merge: node["autoMergeRequest"]["mergeMethod"].text().and_then(MergeMethod::from_graphql),
        methods,
        delete_branch_on_merge: flag(repository, "deleteBranchOnMerge"),
        repo_labels,
        reviewers,
        threads,
    })
}

/// `None` when GitHub has no such pull request or this token cannot see it, or when `repo` is not `owner/name`.
pub fn fetch_pull_actions(client: &Client, repo: &str, number: i64) -> Result<Option<PullActions>, GitHubError> {
    let Some((owner, name)) = repo.split_once('/').filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/')) else {
        return Ok(None);
    };
    let response = client.graphql(ACTIONS_DOCUMENT, json!({"owner": owner, "name": name, "number": number}))?;
    Ok(map_pull_actions(&response.data["repository"]))
}

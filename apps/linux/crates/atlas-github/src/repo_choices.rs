//! What a repository offers a pull request that does not exist yet: its default branch, its labels, its open milestones and the people
//! it can be assigned to. Read apart, like the actions, so a field a server does not know costs the choices and not the dialog.

use serde_json::{Value, json};

use crate::client::Client;
use crate::error::GitHubError;
use crate::json::Lenient;
use crate::pull_actions::{Milestone, Permission, Person, RepoLabel, map_milestones, map_people, map_repo_labels};

pub const CHOICES_DOCUMENT: &str = r#"
query ($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) {
    viewerPermission
    defaultBranchRef { name }
    labels(first: 100) { nodes { name color description } }
    assignableUsers(first: 50) { nodes { login name } }
    milestones(first: 50, states: OPEN, orderBy: {field: DUE_DATE, direction: ASC}) { nodes { number title } }
  }
}
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoChoices {
    /// Empty when the repository has no commit yet.
    pub default_branch: String,
    pub permission: Permission,
    pub labels: Vec<RepoLabel>,
    pub milestones: Vec<Milestone>,
    pub assignable: Vec<Person>,
}

impl RepoChoices {
    /// Labels, milestones and assignees are for those with triage rights or more; a pull request can be opened with read access.
    pub fn can_triage(&self) -> bool {
        self.permission.can_triage()
    }
}

/// `None` when GitHub gave no repository, which is when nothing can be offered.
pub fn map_repo_choices(repository: &Value) -> Option<RepoChoices> {
    repository.is_object().then(|| RepoChoices {
        default_branch: repository["defaultBranchRef"]["name"].text().unwrap_or_default().to_string(),
        permission: Permission::from_graphql(repository["viewerPermission"].text()),
        labels: map_repo_labels(&repository["labels"]["nodes"]),
        milestones: map_milestones(&repository["milestones"]["nodes"]),
        assignable: map_people(&repository["assignableUsers"]["nodes"]),
    })
}

pub fn fetch_repo_choices(client: &Client, repo: &str) -> Result<Option<RepoChoices>, GitHubError> {
    let Some((owner, name)) =
        repo.split_once('/').filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/'))
    else {
        return Ok(None);
    };
    let response = client.graphql(CHOICES_DOCUMENT, json!({"owner": owner, "name": name}))?;
    Ok(map_repo_choices(&response.data["repository"]))
}

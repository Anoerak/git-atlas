//! The projects (GitHub Projects) a pull request is in, and the ones it can be added to. Read apart from the page, because a token
//! without the `project` scope is refused these fields and the page must not go with them, and written with two mutations.
//! The answer to a read that was refused is not an empty list: it is an error, so that nothing says "no projects" when it could not look.

use atlas_core::text::tl;
use atlas_core::tlf;
use serde_json::{Value, json};

use crate::client::Client;
use crate::error::GitHubError;
use crate::hosts::service;
use crate::json::Lenient;
use crate::pull_write::{mutate, node_ok, refused};

const PROJECT: &str = "id number title url closed viewerCanUpdate";

/// What a repository and its owner offer, and what the pull request is in. Fifty of each, which GitHub lists newest first.
fn read_document() -> String {
    format!(
        r#"
query ($owner: String!, $name: String!, $number: Int!) {{
  repository(owner: $owner, name: $name) {{
    projectsV2(first: 50) {{ nodes {{ {PROJECT} }} }}
    owner {{ ... on ProjectV2Owner {{ projectsV2(first: 50) {{ nodes {{ {PROJECT} }} }} }} }}
    pullRequest(number: $number) {{
      id
      projectItems(first: 30, includeArchived: false) {{
        nodes {{ id project {{ {PROJECT} }} fieldValueByName(name: "Status") {{ ... on ProjectV2ItemFieldSingleSelectValue {{ name }} }} }}
      }}
    }}
  }}
}}
"#
    )
}

const ADD: &str = "mutation($project: ID!, $content: ID!) { addProjectV2ItemById(input: {projectId: $project, contentId: $content}) { item { id } } }";
const REMOVE: &str = "mutation($project: ID!, $item: ID!) { deleteProjectV2Item(input: {projectId: $project, itemId: $item}) { deletedItemId } }";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub number: i64,
    pub title: String,
    pub url: String,
    pub closed: bool,
    /// Whether the person may add to it and take from it.
    pub can_update: bool,
}

/// The pull request as a card of a project, with the value of the project's Status column when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectItem {
    pub id: String,
    pub project: Project,
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullProjects {
    /// The node id of the pull request, which is what an item is made from.
    pub content_id: String,
    pub items: Vec<ProjectItem>,
    /// Open projects the person may change that the pull request is not in: those linked to the repository first, then the owner's.
    pub offered: Vec<Project>,
}

fn flag(node: &Value, key: &str) -> bool {
    node[key].flag().unwrap_or(false)
}

fn map_project(node: &Value) -> Option<Project> {
    Some(Project {
        id: node["id"].text().filter(|id| !id.is_empty())?.to_string(),
        number: node["number"].int().unwrap_or(0),
        title: node["title"].text().filter(|title| !title.is_empty())?.to_string(),
        url: node["url"].text().unwrap_or_default().to_string(),
        closed: flag(node, "closed"),
        can_update: flag(node, "viewerCanUpdate"),
    })
}

/// `None` when GitHub gave no pull request or no id for it.
pub fn map_pull_projects(repository: &Value) -> Option<PullProjects> {
    let node = &repository["pullRequest"];
    let content_id = node["id"].text().filter(|id| !id.is_empty())?.to_string();
    let items: Vec<ProjectItem> = node["projectItems"]["nodes"]
        .items()
        .iter()
        .filter_map(|item| {
            Some(ProjectItem {
                id: item["id"].text().filter(|id| !id.is_empty())?.to_string(),
                project: map_project(&item["project"])?,
                status: item["fieldValueByName"]["name"].text().filter(|name| !name.is_empty()).map(str::to_string),
            })
        })
        .collect();
    let mut offered: Vec<Project> = Vec::new();
    for list in [&repository["projectsV2"]["nodes"], &repository["owner"]["projectsV2"]["nodes"]] {
        for project in list.items().iter().filter_map(map_project) {
            let taken = items.iter().any(|item| item.project.id == project.id)
                || offered.iter().any(|known| known.id == project.id);
            if !taken && !project.closed && project.can_update {
                offered.push(project);
            }
        }
    }
    Some(PullProjects { content_id, items, offered })
}

/// Whether GitHub's sentence is about a token that lacks what projects need, so the window can say what to do.
pub fn looks_like_missing_scope(message: &str) -> bool {
    let text = message.to_lowercase();
    text.contains("scope")
        || text.contains("insufficient")
        || text.contains("forbidden")
        || text.contains("not accessible")
}

pub fn fetch_pull_projects(client: &Client, repo: &str, number: i64) -> Result<PullProjects, GitHubError> {
    let Some((owner, name)) = repo
        .split_once('/')
        .filter(|(owner, name)| !owner.is_empty() && !name.is_empty() && !name.contains('/'))
        .filter(|_| number > 0)
    else {
        return Err(refused(&tl("That is not a pull request of a repository.")));
    };
    let response = client.graphql(&read_document(), json!({"owner": owner, "name": name, "number": number}))?;
    // A field that GitHub refused comes back as an error beside the rest of the data: that is not a list that happens to be empty.
    if let Some(problem) = response.warnings.first() {
        return Err(GitHubError::Api(problem.clone()));
    }
    map_pull_projects(&response.data["repository"])
        .ok_or_else(|| GitHubError::Api(tlf!("{service} did not give this pull request.", service = service())))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Add { project_id: String, title: String },
    Remove { project_id: String, item_id: String, title: String },
}

impl Change {
    fn title(&self) -> &str {
        match self {
            Self::Add { title, .. } | Self::Remove { title, .. } => title,
        }
    }
}

/// Takes the pull request out of some projects and puts it in others. Each change is made once and the rest go on after a refusal;
/// what was refused comes back as one sentence naming the project, so the person can see what did not happen. A token that is no
/// longer good stops it at once.
pub fn change_projects(client: &Client, content_id: &str, changes: &[Change]) -> Result<(), GitHubError> {
    let content = node_ok(content_id)?;
    if changes.is_empty() {
        return Err(refused(&tl("There is nothing to change.")));
    }
    let mut failed: Vec<String> = Vec::new();
    for change in changes {
        let result = match change {
            Change::Add { project_id, .. } => mutate(
                client,
                ADD,
                "addProjectV2ItemById",
                json!({"project": node_ok(project_id)?, "content": content}),
            ),
            Change::Remove { project_id, item_id, .. } => mutate(
                client,
                REMOVE,
                "deleteProjectV2Item",
                json!({"project": node_ok(project_id)?, "item": node_ok(item_id)?}),
            ),
        };
        match result {
            Ok(()) => {}
            Err(
                error @ (GitHubError::Rejected
                | GitHubError::NotSignedIn
                | GitHubError::Saml
                | GitHubError::RateLimited { .. }
                | GitHubError::Cancelled),
            ) => return Err(error),
            // Translators: the name of a project, then why the pull request could not be added to it or removed from it.
            Err(error) => failed.push(tlf!("{name}: {message}", name = change.title(), message = error.message())),
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(GitHubError::Api(failed.join("; "))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(id: &str, title: &str, closed: bool, can_update: bool) -> Value {
        json!({"id": id, "number": 1, "title": title, "url": format!("https://github.com/orgs/o/projects/{id}"), "closed": closed, "viewerCanUpdate": can_update})
    }

    #[test]
    fn the_projects_it_is_in_come_with_their_status_and_the_offer_leaves_out_what_cannot_be_used() {
        let repository = json!({
            "projectsV2": {"nodes": [project("P_1", "Roadmap", false, true), project("P_2", "Old", true, true), project("P_3", "Read only", false, false)]},
            "owner": {"projectsV2": {"nodes": [project("P_1", "Roadmap", false, true), project("P_4", "Backlog", false, true), project("P_5", "Taken", false, true)]}},
            "pullRequest": {"id": "PR_1", "projectItems": {"nodes": [
                {"id": "PVTI_1", "project": project("P_5", "Taken", false, true), "fieldValueByName": {"name": "In progress"}},
                {"id": "PVTI_2", "project": project("P_6", "Archived board", true, false), "fieldValueByName": null},
                {"id": "", "project": project("P_7", "No id", false, true)},
                {"id": "PVTI_3", "project": {"id": "", "title": "x"}}
            ]}}
        });
        let read = map_pull_projects(&repository).unwrap();
        assert_eq!(read.content_id, "PR_1");
        assert_eq!(
            read.items
                .iter()
                .map(|item| (item.id.as_str(), item.project.title.as_str(), item.status.as_deref()))
                .collect::<Vec<_>>(),
            [("PVTI_1", "Taken", Some("In progress")), ("PVTI_2", "Archived board", None)]
        );
        assert_eq!(
            read.offered.iter().map(|project| project.title.as_str()).collect::<Vec<_>>(),
            ["Roadmap", "Backlog"],
            "linked first, no duplicate, no closed, no read-only, none it is in"
        );
    }

    #[test]
    fn without_a_pull_request_or_an_id_nothing_is_read() {
        assert_eq!(map_pull_projects(&json!({})), None);
        assert_eq!(map_pull_projects(&json!({"pullRequest": {"id": ""}})), None);
        let bare = map_pull_projects(&json!({"pullRequest": {"id": "PR_1"}})).unwrap();
        assert!(bare.items.is_empty() && bare.offered.is_empty());
    }

    #[test]
    fn a_sentence_about_a_missing_scope_is_known_and_another_is_not() {
        assert!(looks_like_missing_scope("Your token has not been granted the required scopes to execute this query."));
        assert!(looks_like_missing_scope("Resource not accessible by personal access token"));
        assert!(!looks_like_missing_scope("Could not resolve to a Repository with the name 'o/x'."));
    }

    #[test]
    fn the_query_asks_for_the_fields_the_reader_maps() {
        let query = read_document();
        for word in [
            "projectsV2",
            "projectItems",
            "fieldValueByName",
            "ProjectV2Owner",
            "viewerCanUpdate",
            "includeArchived: false",
        ] {
            assert!(query.contains(word), "{word}");
        }
    }
}

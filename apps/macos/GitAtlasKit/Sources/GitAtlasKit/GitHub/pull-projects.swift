import Foundation

// The projects (GitHub Projects) a pull request is in, and the ones it can be added to. Read apart from the pull request, because
// a token without the project scope is refused these fields. A refused read is an error, never an empty list: nothing may say
// "no projects" when it could not look.

public struct Project: Equatable, Sendable {
  public var id: String
  public var title: String
  public var closed: Bool
  public var canUpdate: Bool
}

// The pull request as a card of a project, with the value of the project's Status column when it has one.
public struct ProjectItem: Equatable, Sendable {
  public var id: String
  public var project: Project
  public var status: String?
}

public struct PullProjects: Equatable, Sendable {
  // The pull request's node id, which is what an item is made from.
  public var contentId: String
  public var items: [ProjectItem]
  // Open projects the person may change that it is not in: those linked to the repository first, then the owner's.
  public var offered: [Project]
}

private let projectFields = "id title closed viewerCanUpdate"

// Fifty of each, which GitHub lists newest first.
let pullProjectsDocument = """
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    projectsV2(first: 50) { nodes { \(projectFields) } }
    owner { ... on ProjectV2Owner { projectsV2(first: 50) { nodes { \(projectFields) } } } }
    pullRequest(number: $number) {
      id
      projectItems(first: 30, includeArchived: false) {
        nodes { id project { \(projectFields) } fieldValueByName(name: "Status") { ... on ProjectV2ItemFieldSingleSelectValue { name } } }
      }
    }
  }
}
"""

private func project(_ node: JSON) -> Project? {
  guard let id = node["id"].string, !id.isEmpty, let title = node["title"].string, !title.isEmpty else { return nil }
  return Project(id: id, title: title, closed: node["closed"].bool == true, canUpdate: node["viewerCanUpdate"].bool == true)
}

func mapPullProjects(_ repository: JSON) -> PullProjects? {
  let node = repository["pullRequest"]
  guard let contentId = node["id"].string, !contentId.isEmpty else { return nil }
  let items = node["projectItems"]["nodes"].array.compactMap { item -> ProjectItem? in
    guard let id = item["id"].string, !id.isEmpty, let found = project(item["project"]) else { return nil }
    return ProjectItem(id: id, project: found, status: item["fieldValueByName"]["name"].string.flatMap { $0.isEmpty ? nil : $0 })
  }
  var offered: [Project] = []
  for list in [repository["projectsV2"]["nodes"], repository["owner"]["projectsV2"]["nodes"]] {
    for found in list.array.compactMap(project) where !found.closed && found.canUpdate {
      if !items.contains(where: { $0.project.id == found.id }) && !offered.contains(where: { $0.id == found.id }) { offered.append(found) }
    }
  }
  return PullProjects(contentId: contentId, items: items, offered: offered)
}

public func fetchPullProjects(_ client: GitHubClient, repo: String, number: Int) async throws -> PullProjects {
  let parts = repo.split(separator: "/", omittingEmptySubsequences: false)
  guard parts.count == 2, parts.allSatisfy({ !$0.isEmpty }), number > 0 else { throw GitHubError.api(String(localized: "That is not a pull request of a repository.", bundle: .module)) }
  let answer = try await client.graphql(pullProjectsDocument, variables: ["owner": .string(String(parts[0])), "name": .string(String(parts[1])), "number": .number(Double(number))])
  // A field GitHub refused comes back as an error beside the rest of the data.
  if let problem = answer.warnings.first { throw GitHubError.api(problem) }
  guard let found = mapPullProjects(answer.data["repository"]) else { throw GitHubError.api(String(localized: "GitHub did not give this pull request.", bundle: .module)) }
  return found
}

// Whether GitHub's sentence is about a token that lacks what projects need, so the app can say what to do.
public func looksLikeMissingScope(_ message: String) -> Bool {
  let text = message.lowercased()
  return ["scope", "insufficient", "forbidden", String(localized: "not accessible", bundle: .module)].contains { text.contains($0) }
}

public enum ProjectChange: Equatable, Sendable {
  case add(projectId: String, title: String)
  case remove(projectId: String, itemId: String, title: String)

  var title: String {
    switch self {
    case .add(_, let title), .remove(_, _, let title): title
    }
  }
}

private let addItemMutation = "mutation($project: ID!, $content: ID!) { addProjectV2ItemById(input: {projectId: $project, contentId: $content}) { item { id } } }"
private let removeItemMutation = "mutation($project: ID!, $item: ID!) { deleteProjectV2Item(input: {projectId: $project, itemId: $item}) { deletedItemId } }"

// Each change is made once and the rest go on after a refusal, which comes back naming the project, so that the person sees what
// did not happen. A token that is no longer good stops it at once.
public func changeProjects(_ client: GitHubClient, contentId: String, changes: [ProjectChange]) async throws {
  if changes.isEmpty { throw GitHubError.api(String(localized: "There is nothing to change.", bundle: .module)) }
  var failed: [String] = []
  for change in changes {
    do {
      switch change {
      case .add(let projectId, _):
        try await client.mutate(addItemMutation, field: "addProjectV2ItemById", variables: ["project": .string(projectId), "content": .string(contentId)])
      case .remove(let projectId, let itemId, _):
        try await client.mutate(removeItemMutation, field: "deleteProjectV2Item", variables: ["project": .string(projectId), "item": .string(itemId)])
      }
    } catch GitHubError.api(let text), GitHubError.network(let text) {
      failed.append("\(change.title): \(text)")
    }
  }
  if !failed.isEmpty { throw GitHubError.api(failed.joined(separator: "; ")) }
}

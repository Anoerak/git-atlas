import Foundation

// What a repository offers a pull request: its default branch, labels, open milestones and the people it can be assigned to. Read
// apart from the pull request, so a field a server does not know costs the choices and not the dialog.
public struct RepoChoices: Equatable, Sendable {
  public struct Label: Equatable, Sendable {
    public var name: String
    public var color: String
    public var description: String
  }

  public struct Milestone: Equatable, Sendable {
    public var number: Int
    public var title: String
  }

  // Empty when the repository has no commit yet.
  public var defaultBranch: String
  // Labels, milestones and assignees are for those with triage rights or more; opening a pull request needs less.
  public var canTriage: Bool
  public var labels: [Label]
  public var milestones: [Milestone]
  public var assignable: [String]
}

let repoChoicesDocument = """
query ($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) {
    viewerPermission
    defaultBranchRef { name }
    labels(first: 100) { nodes { name color description } }
    assignableUsers(first: 50) { nodes { login } }
    milestones(first: 50, states: OPEN, orderBy: {field: DUE_DATE, direction: ASC}) { nodes { number title } }
  }
}
"""

// Nil when GitHub gave no repository, which is when nothing can be offered.
func mapRepoChoices(_ repository: JSON) -> RepoChoices? {
  guard case .object = repository else { return nil }
  return RepoChoices(
    defaultBranch: repository["defaultBranchRef"]["name"].string ?? "",
    canTriage: ["ADMIN", "MAINTAIN", "WRITE", "TRIAGE"].contains(repository["viewerPermission"].string ?? ""),
    labels: repository["labels"]["nodes"].array.compactMap { node in
      node["name"].string.map { .init(name: $0, color: node["color"].string ?? "", description: node["description"].string ?? "") }
    },
    milestones: repository["milestones"]["nodes"].array.compactMap { node in
      guard let number = node["number"].int, let title = node["title"].string else { return nil }
      return .init(number: number, title: title)
    },
    assignable: repository["assignableUsers"]["nodes"].array.compactMap { $0["login"].string })
}

public func fetchRepoChoices(_ client: GitHubClient, repo: String) async throws -> RepoChoices? {
  let parts = repo.split(separator: "/", omittingEmptySubsequences: false)
  guard parts.count == 2, parts.allSatisfy({ !$0.isEmpty }) else { return nil }
  let answer = try await client.graphql(repoChoicesDocument, variables: ["owner": .string(String(parts[0])), "name": .string(String(parts[1]))])
  return mapRepoChoices(answer.data["repository"])
}

import Foundation

// What an author is to the repository, from GitHub's word for it.
private func associationText(_ word: String) -> String {
  switch word {
  case "owner": String(localized: "Owner", bundle: .module)
  case "member": String(localized: "Member", bundle: .module)
  case "collaborator": String(localized: "Collaborator", bundle: .module)
  case "contributor": String(localized: "Contributor", bundle: .module)
  default: word.replacingOccurrences(of: "_", with: " ").capitalized
  }
}

public struct PullLabel: Sendable, Equatable {
  public var name: String
  // Six hex digits, as GitHub sends it, or empty.
  public var color: String
}

// One comment as GitHub renders it: `html` is the `bodyHTML` GitHub made from the markdown, already sanitised by GitHub.
public struct ConversationComment: Sendable, Equatable, Identifiable {
  public var id: String
  public var author: String
  public var avatarUrl: String
  public var association: String
  public var createdAt: String
  public var html: String
  public var url: String
  // Only on a comment in a review thread: the lines of the diff it is about.
  public var diffHunk: String
}

public enum ReviewVerdict: String, Sendable { case approved, changesRequested, commented, dismissed, pending }

public struct PullReview: Sendable, Equatable, Identifiable {
  public var id: String
  public var author: String
  public var avatarUrl: String
  public var verdict: ReviewVerdict
  public var submittedAt: String
  public var html: String
  public var url: String
}

public struct ReviewThread: Sendable, Equatable, Identifiable {
  public var id: String
  public var path: String
  public var line: Int?
  public var isResolved: Bool
  public var isOutdated: Bool
  public var comments: [ConversationComment]
}

// What the conversation panel shows: the description, the comments, the reviews and their threads, and the merge state.
public struct PullConversation: Sendable, Equatable {
  public var number: Int
  public var repo: String
  public var title: String
  public var url: String
  public var state: PullRequestState
  public var isDraft: Bool
  public var author: String
  public var avatarUrl: String
  public var createdAt: String
  public var mergedAt: String?
  public var closedAt: String?
  public var mergedBy: String?
  public var branch: String
  public var base: String
  public var commitCount: Int
  public var descriptionHTML: String
  public var labels: [PullLabel]
  public var assignees: [String]
  // GitHub's mergeStateStatus: CLEAN, BEHIND, BLOCKED, DIRTY, DRAFT, HAS_HOOKS, UNSTABLE or UNKNOWN.
  public var mergeStatus: String
  public var comments: [ConversationComment]
  public var commentCount: Int
  public var reviews: [PullReview]
  public var reviewCount: Int
  public var threads: [ReviewThread]
  public var threadCount: Int
}

// Read when a pull request is selected, apart from the inspector's query, so a field this server does not know fails this panel and not the inspector.
public let conversationDocument = """
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt mergedAt closedAt headRefName baseRefName mergeStateStatus bodyHTML
      author { login avatarUrl }
      mergedBy { login }
      commits { totalCount }
      labels(first: 20) { nodes { name color } }
      assignees(first: 10) { nodes { login } }
      comments(first: 50) { totalCount nodes { id bodyHTML createdAt url authorAssociation author { login avatarUrl } } }
      reviews(first: 50) { totalCount nodes { id state bodyHTML submittedAt url author { login avatarUrl } } }
      reviewThreads(first: 30) { totalCount nodes { id isResolved isOutdated path line
        comments(first: 20) { nodes { id bodyHTML createdAt url diffHunk authorAssociation author { login avatarUrl } } } } }
    }
  }
}
"""

private func comment(_ node: JSON) -> ConversationComment? {
  guard let id = node["id"].string else { return nil }
  let association = (node["authorAssociation"].string ?? "NONE").lowercased()
  return ConversationComment(
    id: id, author: node["author"]["login"].string ?? "ghost", avatarUrl: node["author"]["avatarUrl"].string ?? "",
    association: ["none", "first_time_contributor", "first_timer", "mannequin"].contains(association) ? "" : associationText(association),
    createdAt: node["createdAt"].string ?? "", html: node["bodyHTML"].string ?? "", url: node["url"].string ?? "", diffHunk: node["diffHunk"].string ?? "")
}

private func review(_ node: JSON) -> PullReview? {
  guard let id = node["id"].string else { return nil }
  let verdict: ReviewVerdict = switch node["state"].string {
  case "APPROVED": .approved
  case "CHANGES_REQUESTED": .changesRequested
  case "DISMISSED": .dismissed
  case "PENDING": .pending
  default: .commented
  }
  return PullReview(id: id, author: node["author"]["login"].string ?? "ghost", avatarUrl: node["author"]["avatarUrl"].string ?? "", verdict: verdict,
                    submittedAt: node["submittedAt"].string ?? "", html: node["bodyHTML"].string ?? "", url: node["url"].string ?? "")
}

private func label(_ node: JSON) -> PullLabel? {
  guard let name = node["name"].string else { return nil }
  let color = node["color"].string ?? ""
  return PullLabel(name: name, color: color.count == 6 && color.allSatisfy(\.isHexDigit) ? color : "")
}

public func mapPullConversation(_ node: JSON, repo: String) -> PullConversation? {
  guard let number = node["number"].int else { return nil }
  let state: PullRequestState = switch node["state"].string {
  case "MERGED": .merged
  case "CLOSED": .closed
  default: .open
  }
  let threads = node["reviewThreads"]["nodes"].array.compactMap { thread -> ReviewThread? in
    guard let id = thread["id"].string else { return nil }
    return ReviewThread(id: id, path: thread["path"].string ?? "", line: thread["line"].int, isResolved: thread["isResolved"].bool == true,
                        isOutdated: thread["isOutdated"].bool == true, comments: thread["comments"]["nodes"].array.compactMap(comment))
  }
  return PullConversation(
    number: number, repo: repo, title: node["title"].string ?? "", url: node["url"].string ?? "", state: state, isDraft: node["isDraft"].bool == true,
    author: node["author"]["login"].string ?? "ghost", avatarUrl: node["author"]["avatarUrl"].string ?? "", createdAt: node["createdAt"].string ?? "",
    mergedAt: node["mergedAt"].string, closedAt: node["closedAt"].string, mergedBy: node["mergedBy"]["login"].string,
    branch: node["headRefName"].string ?? "", base: node["baseRefName"].string ?? "", commitCount: node["commits"]["totalCount"].int ?? 0,
    descriptionHTML: node["bodyHTML"].string ?? "", labels: node["labels"]["nodes"].array.compactMap(label),
    assignees: node["assignees"]["nodes"].array.compactMap { $0["login"].string }, mergeStatus: node["mergeStateStatus"].string ?? "UNKNOWN",
    comments: node["comments"]["nodes"].array.compactMap(comment), commentCount: node["comments"]["totalCount"].int ?? 0,
    reviews: node["reviews"]["nodes"].array.compactMap(review), reviewCount: node["reviews"]["totalCount"].int ?? 0,
    threads: threads, threadCount: node["reviewThreads"]["totalCount"].int ?? 0)
}

public func fetchPullConversation(_ client: GitHubClient, repo: String, number: Int) async throws -> PullConversation? {
  let parts = repo.split(separator: "/").map(String.init)
  guard parts.count == 2 else { return nil }
  let variables: [String: JSON] = ["owner": .string(parts[0]), "name": .string(parts[1]), "number": .number(Double(number))]
  let response = try await client.graphql(conversationDocument, variables: variables)
  return mapPullConversation(response.data["repository"]["pullRequest"], repo: repo)
}

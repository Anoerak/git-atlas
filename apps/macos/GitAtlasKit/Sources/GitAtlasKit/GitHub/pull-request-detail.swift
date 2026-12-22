import Foundation

public enum CheckStatus: String, Sendable, Equatable { case passed, failed, running, queued }

public struct CheckItem: Sendable, Equatable, Identifiable {
  public var name: String
  public var status: CheckStatus
  public var startedAt: String?
  public var completedAt: String?
  public var id: String { name }

  // 1m 12s for a finished check, the time so far for a running one, nothing for one that has not started.
  public func duration(now: Date) -> String? {
    guard let start = startedAt.flatMap(parseTimestamp) else { return nil }
    let end = completedAt.flatMap(parseTimestamp) ?? (status == .running ? now : nil)
    guard let end else { return nil }
    let seconds = max(0, Int(end.timeIntervalSince(start).rounded()))
    return seconds >= 60 ? "\(seconds / 60)m \(seconds % 60)s" : "\(seconds)s"
  }
}

public enum PullRequestState: String, Sendable { case open, merged, closed }

// What the inspector shows for one pull request: more than the search result carries, fetched when it is selected.
public struct PullRequestDetail: Sendable, Equatable {
  public var number: Int
  public var repo: String
  public var title: String
  public var url: String
  public var state: PullRequestState
  public var isDraft: Bool
  public var author: String
  public var createdAt: String
  public var branch: String
  public var base: String
  public var additions: Int
  public var deletions: Int
  public var changedFiles: Int
  public var reviewDecision: ReviewState
  public var mergeable: MergeableState
  public var requestedReviewers: [String]
  public var checks: [CheckItem]
  // The files of the pull request, as many as were read (see maxFilePages). A renamed file carries its new path only.
  public var files: [FileChange] = []
}

// A hundred files a page; a pull request with more is read page by page up to this many pages, and the inspector says how many it shows.
let maxFilePages = 5

public let detailDocument = """
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      number title url state isDraft createdAt headRefName baseRefName additions deletions changedFiles reviewDecision mergeable
      author { login }
      files(first: 100) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
      reviewRequests(first: 10) { nodes { requestedReviewer { __typename ... on User { login name } ... on Team { name } } } }
      commits(last: 1) { nodes { commit { statusCheckRollup { contexts(first: 100) { nodes {
        __typename
        ... on CheckRun { name status conclusion startedAt completedAt }
        ... on StatusContext { context state createdAt }
      } } } } } }
    }
  }
}
"""

// The pages after the first, which carry nothing but files.
public let moreFilesDocument = """
query ($owner: String!, $name: String!, $number: Int!, $after: String!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      files(first: 100, after: $after) { nodes { path additions deletions changeType } pageInfo { hasNextPage endCursor } }
    }
  }
}
"""

private func changedFile(_ node: JSON) -> FileChange? {
  guard let path = node["path"].string else { return nil }
  let status: ChangeStatus = switch node["changeType"].string {
  case "ADDED": .A
  case "DELETED": .D
  case "RENAMED": .R
  case "COPIED": .C
  case "CHANGED": .T
  default: .M
  }
  return FileChange(path: path, oldPath: nil, status: status, additions: node["additions"].int, deletions: node["deletions"].int)
}

private func checkItem(_ node: JSON) -> CheckItem? {
  switch node["__typename"].string {
  case "CheckRun":
    guard let name = node["name"].string else { return nil }
    let status: CheckStatus
    switch node["status"].string {
    case "COMPLETED":
      let ok: Set = ["SUCCESS", "NEUTRAL", "SKIPPED"]
      status = ok.contains(node["conclusion"].string ?? "") ? .passed : .failed
    case "IN_PROGRESS": status = .running
    default: status = .queued
    }
    return CheckItem(name: name, status: status, startedAt: node["startedAt"].string, completedAt: node["completedAt"].string)
  case "StatusContext":
    guard let name = node["context"].string else { return nil }
    let status: CheckStatus = switch node["state"].string {
    case "SUCCESS": .passed
    case "FAILURE", "ERROR": .failed
    default: .running
    }
    return CheckItem(name: name, status: status, startedAt: node["createdAt"].string, completedAt: nil)
  default: return nil
  }
}

public func mapPullRequestDetail(_ node: JSON, repo: String) -> PullRequestDetail? {
  guard let number = node["number"].int, let url = node["url"].string else { return nil }
  let reviewers = node["reviewRequests"]["nodes"].array.compactMap { request -> String? in
    let who = request["requestedReviewer"]
    return who["name"].string.flatMap { $0.isEmpty ? nil : $0 } ?? who["login"].string
  }
  let state: PullRequestState = switch node["state"].string {
  case "MERGED": .merged
  case "CLOSED": .closed
  default: .open
  }
  let contexts = node["commits"]["nodes"].array.first?["commit"]["statusCheckRollup"]["contexts"]["nodes"].array ?? []
  let reviewByDecision: [String: ReviewState] = ["APPROVED": .approved, "CHANGES_REQUESTED": .changesRequested, "REVIEW_REQUIRED": .required]
  return PullRequestDetail(
    number: number, repo: repo, title: node["title"].string ?? "", url: url, state: state, isDraft: node["isDraft"].bool == true,
    author: node["author"]["login"].string ?? "ghost", createdAt: node["createdAt"].string ?? "",
    branch: node["headRefName"].string ?? "", base: node["baseRefName"].string ?? "",
    additions: node["additions"].int ?? 0, deletions: node["deletions"].int ?? 0, changedFiles: node["changedFiles"].int ?? 0,
    reviewDecision: reviewByDecision[node["reviewDecision"].string ?? ""] ?? .none,
    mergeable: node["mergeable"].string == "CONFLICTING" ? .conflicting : (node["mergeable"].string == "MERGEABLE" ? .mergeable : .unknown),
    requestedReviewers: reviewers, checks: contexts.compactMap(checkItem), files: node["files"]["nodes"].array.compactMap(changedFile)
  )
}

public func fetchPullRequestDetail(_ client: GitHubClient, repo: String, number: Int) async throws -> PullRequestDetail? {
  let parts = repo.split(separator: "/").map(String.init)
  guard parts.count == 2 else { return nil }
  let variables: [String: JSON] = ["owner": .string(parts[0]), "name": .string(parts[1]), "number": .number(Double(number))]
  let response = try await client.graphql(detailDocument, variables: variables)
  let node = response.data["repository"]["pullRequest"]
  guard var detail = mapPullRequestDetail(node, repo: repo) else { return nil }
  var page = node["files"]["pageInfo"]
  var pages = 1
  while page["hasNextPage"].bool == true, let cursor = page["endCursor"].string, pages < maxFilePages {
    // The first page already arrived, so a later page that fails leaves a shorter list, and the inspector says how many files it shows.
    guard let more = try? await client.graphql(moreFilesDocument, variables: variables.merging(["after": .string(cursor)]) { $1 }) else { break }
    let files = more.data["repository"]["pullRequest"]["files"]
    detail.files += files["nodes"].array.compactMap(changedFile)
    page = files["pageInfo"]
    pages += 1
  }
  return detail
}

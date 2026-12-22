import Foundation

public enum SearchKind: Sendable { case mine, review }

public struct SearchJob: Sendable, Equatable {
  public var kind: SearchKind
  public var query: String
}

public struct SearchScope: Sendable, Equatable {
  public var repos: [String]
  public var orgs: [String]

  public init(repos: [String] = [], orgs: [String] = []) {
    self.repos = repos
    self.orgs = orgs
  }
}

public let reposPerQuery = 5

public let searchDocument = """
query ($q: String!, $after: String) {
  search(type: ISSUE, query: $q, first: 100, after: $after) {
    pageInfo { hasNextPage endCursor }
    nodes {
      __typename
      ... on PullRequest {
        number title url isDraft createdAt updatedAt reviewDecision headRefName mergeable isCrossRepository
        author { __typename login avatarUrl(size: 48) }
        labels(first: 5) { nodes { name } }
        repository { nameWithOwner }
        reviewRequests(first: 1) { totalCount }
        commits(last: 1) {
          nodes {
            commit {
              statusCheckRollup {
                state
                contexts(first: 1) {
                  checkRunCountsByState { state count }
                  statusContextCountsByState { state count }
                }
              }
            }
          }
        }
      }
    }
  }
}
"""

func chunked<T>(_ items: [T], size: Int) -> [[T]] {
  stride(from: 0, to: items.count, by: size).map { Array(items[$0..<min($0 + size, items.count)]) }
}

// Several repo: qualifiers are OR-ed by GitHub, so each chunk covers up to reposPerQuery repos. Organizations get one query
// each, because mixing repo: and org: qualifiers would AND them. Without a scope the search is not narrowed (one empty qualifier).
public func buildScopeQualifiers(_ scope: SearchScope) -> [String] {
  let repoChunks = chunked(scope.repos, size: reposPerQuery).map { $0.map { "repo:\($0)" }.joined(separator: " ") }
  let orgQueries = scope.orgs.map { "org:\($0) archived:false" }
  let all = repoChunks + orgQueries
  return all.isEmpty ? [""] : all
}

public func buildSearchJobs(_ scope: SearchScope) -> [SearchJob] {
  buildScopeQualifiers(scope).flatMap { qualifiers in
    [
      SearchJob(kind: .mine, query: "is:pr is:open sort:updated-desc author:@me \(qualifiers)".trimmingCharacters(in: .whitespaces)),
      SearchJob(kind: .review, query: "is:pr is:open -is:draft sort:updated-desc review-requested:@me \(qualifiers)".trimmingCharacters(in: .whitespaces)),
    ]
  }
}

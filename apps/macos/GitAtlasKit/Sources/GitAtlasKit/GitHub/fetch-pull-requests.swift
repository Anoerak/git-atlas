import Foundation

public struct FetchScope: Sendable, Equatable {
  public var search: SearchScope
  public var excludePatterns: [String]

  public init(search: SearchScope = SearchScope(), excludePatterns: [String] = []) {
    self.search = search
    self.excludePatterns = excludePatterns
  }
}

public struct FetchResult: Sendable, Equatable {
  public var mine: [PullRequest]
  public var review: [PullRequest]
  public var warnings: [String]
  public var samlBlocked: Bool
}

private let concurrency = 4
private let maxPages = 10

private struct PagesResult: Sendable {
  var prs: [PullRequest] = []
  var warnings: [String] = []
  var samlBlocked = false
}

private func searchAllPages(_ client: GitHubClient, query: String) async throws -> PagesResult {
  var found = PagesResult()
  var after: String?
  for _ in 0..<maxPages {
    let response = try await client.graphql(searchDocument, variables: ["q": .string(query), "after": after.map(JSON.string) ?? .null])
    found.warnings += response.warnings
    if response.samlBlocked { found.samlBlocked = true }
    let search = response.data["search"]
    guard search.isObject else { throw GitHubError.api(String(localized: "Unexpected response: missing search result", bundle: .module)) }
    found.prs += search["nodes"].array.compactMap(mapSearchNode)
    guard search["pageInfo"]["hasNextPage"].bool == true, let cursor = search["pageInfo"]["endCursor"].string else { break }
    after = cursor
  }
  return found
}

// Runs the jobs a few at a time and keeps their order.
public func mapConcurrently<T: Sendable, R: Sendable>(_ items: [T], limit: Int, _ transform: @escaping @Sendable (T) async throws -> R) async throws -> [R] {
  try await withThrowingTaskGroup(of: (Int, R).self) { group in
    var results = [R?](repeating: nil, count: items.count)
    var next = 0
    func addNext() {
      guard next < items.count else { return }
      let index = next, item = items[next]
      next += 1
      group.addTask { (index, try await transform(item)) }
    }
    for _ in 0..<min(limit, items.count) { addNext() }
    while let (index, value) = try await group.next() {
      results[index] = value
      addNext()
    }
    return results.compactMap { $0 }
  }
}

private func uniqueByURL(_ prs: [PullRequest]) -> [PullRequest] {
  var seen = Set<String>()
  return prs.filter { seen.insert($0.url).inserted }
}

public func fetchPullRequests(_ client: GitHubClient, scope: FetchScope) async throws -> FetchResult {
  let jobs = buildSearchJobs(scope.search)
  let results = try await mapConcurrently(jobs, limit: concurrency) { try await searchAllPages(client, query: $0.query) }
  func collect(_ kind: SearchKind) -> [PullRequest] {
    let all = zip(jobs, results).filter { $0.0.kind == kind }.flatMap { $0.1.prs }
    return uniqueByURL(all).filter { !isExcluded($0.repo, patterns: scope.excludePatterns) }
  }
  var warnings: [String] = []
  for warning in results.flatMap(\.warnings) where !warnings.contains(warning) { warnings.append(warning) }
  return FetchResult(mine: collect(.mine), review: collect(.review), warnings: warnings, samlBlocked: results.contains { $0.samlBlocked })
}

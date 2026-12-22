import Foundation

private let checksByRollup: [String: ChecksState] = ["SUCCESS": .success, "FAILURE": .failure, "ERROR": .failure, "PENDING": .pending, "EXPECTED": .pending]
private let reviewByDecision: [String: ReviewState] = ["APPROVED": .approved, "CHANGES_REQUESTED": .changesRequested, "REVIEW_REQUIRED": .required]
private let passedStates: Set<String> = ["SUCCESS", "NEUTRAL", "SKIPPED"]
private let pendingStates: Set<String> = ["PENDING", "QUEUED", "IN_PROGRESS", "WAITING", "EXPECTED", "STALE"]
private let failedStates: Set<String> = ["FAILURE", "ERROR", "TIMED_OUT", "CANCELLED", "ACTION_REQUIRED", "STARTUP_FAILURE"]

private func countChecks(_ contexts: JSON) -> CheckCounts? {
  guard contexts.isObject else { return nil }
  var counts = CheckCounts(passed: 0, failed: 0, pending: 0)
  for entry in contexts["checkRunCountsByState"].array + contexts["statusContextCountsByState"].array {
    let state = entry["state"].string ?? ""
    let count = entry["count"].int ?? 0
    if passedStates.contains(state) { counts.passed += count } else if failedStates.contains(state) { counts.failed += count } else if pendingStates.contains(state) { counts.pending += count }
  }
  return counts
}

// One search result node of the pull request search, or nil when it is not a usable pull request.
public func mapSearchNode(_ node: JSON) -> PullRequest? {
  guard node["__typename"].string == "PullRequest",
    let number = node["number"].int, let url = node["url"].string,
    let updatedAt = node["updatedAt"].string, let repo = node["repository"]["nameWithOwner"].string
  else { return nil }
  let rollup = node["commits"]["nodes"].array.first?["commit"]["statusCheckRollup"] ?? .null
  let author = node["author"]
  return PullRequest(
    number: number, title: node["title"].string ?? "", url: url, repo: repo,
    isDraft: node["isDraft"].bool == true,
    createdAt: node["createdAt"].string ?? updatedAt, updatedAt: updatedAt,
    author: author["login"].string ?? "ghost", authorIsBot: author["__typename"].string == "Bot",
    branch: node["headRefName"].string ?? "", isCrossRepository: node["isCrossRepository"].bool == true,
    labels: node["labels"]["nodes"].array.compactMap { $0["name"].string },
    mergeable: MergeableState(rawValue: (node["mergeable"].string ?? "").lowercased()).flatMap { $0 == .unknown ? nil : $0 } ?? .unknown,
    checks: checksByRollup[rollup["state"].string ?? ""] ?? .none,
    checkCounts: countChecks(rollup["contexts"]),
    review: reviewByDecision[node["reviewDecision"].string ?? ""] ?? .none,
    hasPendingReviewRequests: (node["reviewRequests"]["totalCount"].int ?? 0) > 0,
    authorAvatar: author["avatarUrl"].string
  )
}

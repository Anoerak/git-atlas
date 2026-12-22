import Foundation

// What the builder needs of one open repository.
public struct SnapshotRepoInput: Sendable {
  public var name: String
  public var path: String
  public var graph: GraphData?
  public var status: StatusData?

  public init(name: String, path: String, graph: GraphData?, status: StatusData?) {
    self.name = name
    self.path = path
    self.graph = graph
    self.status = status
  }
}

private let maxPulls = 8
private let maxThreads = 6
private let maxGraphRows = 8
private let maxChecks = 3

// Pure: the same inputs give the same snapshot, so what a widget shows can be tested without a widget.
public func makeSnapshot(
  signedIn: Bool, login: String?, sections: SectionMap?, inbox: [GithubNotification], repos: [SnapshotRepoInput],
  details: [String: PullRequestDetail], now: Date
) -> WidgetSnapshot {
  guard signedIn else {
    var empty = WidgetSnapshot.empty
    empty.generatedAt = now
    empty.repos = repos.map { repoEntry($0, mine: []) }
    return empty
  }
  let review = sections?[.review]?.prs ?? []
  let mine = (sections?[.mine]?.prs ?? []) + (sections?[.drafts]?.prs ?? [])
  let attention = summarizeAttention(sections, notifications: inbox)
  let needs = NeedsSummary(
    total: attention.total, reviews: attention.reviewRequests,
    failing: mine.filter { $0.checks == .failure }.count, changesRequested: mine.filter { $0.review == .changesRequested }.count)

  func pull(_ pr: PullRequest, _ section: String) -> WidgetPull {
    WidgetPull(number: pr.number, title: pr.title, repo: pr.repo, url: pr.url, author: pr.author, section: section, checks: pr.checks, review: pr.review, updatedAt: pr.updatedAt)
  }
  let pulls = (review.map { pull($0, "review") } + mine.map { pull($0, "mine") }).prefix(maxPulls)

  let unread = inbox.filter(\.unread)
  let summary = InboxSummary(
    unread: unread.count, reviewRequested: unread.filter { $0.reason == "review_requested" }.count,
    ciFailures: unread.filter { $0.reason == "ci_activity" }.count)
  let threads = unread.sorted(by: newestFirst).prefix(maxThreads).map {
    WidgetThread(id: $0.id, repo: $0.repo, title: $0.title, reason: $0.reason, subjectType: $0.subjectType, unread: $0.unread, updatedAt: $0.updatedAt, url: $0.webUrl)
  }

  let checks = mine.filter { $0.checks == .pending }.prefix(maxChecks).map { pr -> WidgetChecks in
    let rows = details["\(pr.repo)#\(pr.number)"]?.checks.map { WidgetCheck(name: $0.name, status: $0.status.rawValue, startedAt: $0.startedAt, completedAt: $0.completedAt) } ?? []
    return WidgetChecks(number: pr.number, title: pr.title, repo: pr.repo, url: pr.url, counts: pr.checkCounts, rows: rows)
  }

  return WidgetSnapshot(
    generatedAt: now, signedIn: true, login: login, needs: needs, pulls: Array(pulls), inbox: summary, threads: Array(threads),
    repos: repos.map { repoEntry($0, mine: mine) }, checks: checks)
}

private func repoEntry(_ input: SnapshotRepoInput, mine: [PullRequest]) -> WidgetRepo {
  let status = input.status
  let branch = status?.branch ?? status?.rebase?.branch
  // The pull request of this branch in this repository, if one of mine is open.
  let linked = branch.flatMap { branch in mine.first { $0.branch == branch && ($0.repo.split(separator: "/").last.map(String.init) ?? $0.repo) == input.name } }
  let rows = (input.graph?.rows ?? []).filter { $0.hash != wipHash }
  let head = rows.first { $0.hash == input.graph?.headHash } ?? rows.first
  return WidgetRepo(
    name: input.name, path: input.path, branch: branch, ahead: status?.ahead ?? 0, behind: status?.behind ?? 0,
    changes: (status?.staged.count ?? 0) + (status?.changed.count ?? 0) + (status?.untracked.count ?? 0) + (status?.conflicted.count ?? 0),
    staged: status?.staged.count ?? 0, headHash: head?.hash, headSubject: head?.subject, fetchedAt: status?.fetchedAt,
    operation: status?.operation, step: status?.rebase?.step, total: status?.rebase?.total, conflicts: (status?.conflicted ?? []).map(\.path),
    rows: Array((input.graph?.rows ?? []).prefix(maxGraphRows)), laneCount: input.graph?.laneCount ?? 1,
    prNumber: linked?.number, prChecks: linked?.checkCounts, prReview: linked?.review)
}

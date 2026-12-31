import Foundation

public enum SectionID: String, Sendable, CaseIterable, Codable {
  case mine, review, waiting, drafts, old

  public func title(staleDays: Int) -> String {
    switch self {
    case .mine: String(localized: "My pull requests", bundle: .module)
    case .review: String(localized: "Waiting for my review", bundle: .module)
    case .waiting: String(localized: "Waiting on others", bundle: .module)
    case .drafts: String(localized: "Drafts", bundle: .module)
    case .old: String(localized: "No updates for \(staleDays)+ days", bundle: .module)
    }
  }
}

public struct RepoGroup: Sendable, Equatable {
  public var repo: String
  public var label: String
  public var prs: [PullRequest]
}

public struct PRSection: Sendable, Equatable {
  public var id: SectionID
  public var prs: [PullRequest]
  public var repos: [RepoGroup]
}

public typealias SectionMap = [SectionID: PRSection]

public struct Counts: Sendable, Equatable {
  public var mine: Int
  public var failing: Int
  public var review: Int
}

private func newestFirst(_ left: PullRequest, _ right: PullRequest) -> Bool {
  let l = parseTimestamp(left.updatedAt), r = parseTimestamp(right.updatedAt)
  if let l, let r, l != r { return l > r }
  return left.number > right.number
}

private func uniqueByURL(_ prs: [PullRequest]) -> [PullRequest] {
  var seen = Set<String>()
  return prs.filter { seen.insert($0.url).inserted }
}

private func groupByRepo(_ sorted: [PullRequest]) -> [RepoGroup] {
  var order: [String] = []
  var byRepo: [String: [PullRequest]] = [:]
  for pr in sorted {
    if byRepo[pr.repo] == nil { order.append(pr.repo) }
    byRepo[pr.repo, default: []].append(pr)
  }
  let labels = repoLabels(order)
  return order.map { RepoGroup(repo: $0, label: labels[$0] ?? $0, prs: byRepo[$0] ?? []) }
    .sorted { $0.label.compare($1.label, options: [.caseInsensitive, .diacriticInsensitive]) == .orderedAscending }
}

private func makeSection(_ id: SectionID, _ prs: [PullRequest]) -> PRSection {
  let sorted = prs.sorted(by: newestFirst)
  return PRSection(id: id, prs: sorted, repos: groupByRepo(sorted))
}

public func groupPullRequests(mine: [PullRequest], review: [PullRequest], staleDays: Int, ignoreBots: Bool, now: Date) -> SectionMap {
  let mine = uniqueByURL(mine)
  let mineURLs = Set(mine.map(\.url))
  let cutoff = now.addingTimeInterval(-Double(staleDays) * 86_400)
  func isFresh(_ pr: PullRequest) -> Bool { (parseTimestamp(pr.updatedAt) ?? .distantPast) >= cutoff }
  let open = mine.filter { !$0.isDraft }
  let active = open.filter(isFresh)
  let waiting = active.filter { $0.hasPendingReviewRequests || $0.review == .required }
  let reviewList = uniqueByURL(review).filter { !$0.isDraft && !mineURLs.contains($0.url) && !(ignoreBots && $0.authorIsBot) }
  let byID: [SectionID: [PullRequest]] = [
    .mine: active, .review: reviewList, .waiting: waiting, .drafts: mine.filter(\.isDraft), .old: open.filter { !isFresh($0) },
  ]
  return Dictionary(uniqueKeysWithValues: SectionID.allCases.map { ($0, makeSection($0, byID[$0] ?? [])) })
}

// Keeps the pull requests that pass `keep`, in every section. Sections stay, possibly empty.
public func filterSections(_ sections: SectionMap, keep: (PullRequest) -> Bool) -> SectionMap {
  Dictionary(uniqueKeysWithValues: SectionID.allCases.map { ($0, makeSection($0, (sections[$0]?.prs ?? []).filter(keep))) })
}

public func summarizeCounts(_ sections: SectionMap) -> Counts {
  let mine = sections[.mine]?.prs ?? []
  return Counts(mine: mine.count, failing: mine.filter { $0.checks == .failure }.count, review: sections[.review]?.prs.count ?? 0)
}

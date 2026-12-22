import Foundation
import GitAtlasKit

// The columns a pull request table can be ordered by.
enum PullSort: String, CaseIterable {
  case updated = "Updated", number = "Number", title = "Title", repository = "Repository", review = "Review", checks = "Checks"
}

// One line of the table: a group heading or a pull request, with the values the columns sort by.
nonisolated struct PullRow: Identifiable, Hashable, Sendable {
  let id: String
  let group: String?
  let count: Int
  let pr: PullRequest?
  let repoLabel: String
  let state: PrState?
  let updated: Date

  var isGroup: Bool { group != nil }
  var number: Int { pr?.number ?? 0 }
  var title: String { group ?? pr?.title ?? "" }
  var stateRank: Int { state.flatMap { PrState.allCases.firstIndex(of: $0) } ?? 0 }
  var checksRank: Int { pr.flatMap { ChecksState.allCases.firstIndex(of: $0.checks) } ?? 0 }

  static func == (left: PullRow, right: PullRow) -> Bool { left.id == right.id }
  func hash(into hasher: inout Hasher) { hasher.combine(id) }

  static func heading(_ title: String, count: Int) -> PullRow {
    PullRow(id: "group:\(title)", group: title, count: count, pr: nil, repoLabel: "", state: nil, updated: .distantPast)
  }

  // The group is part of the id, because one pull request can be listed in two groups.
  static func pull(_ pr: PullRequest, in group: String, labels: [String: String]) -> PullRow {
    PullRow(id: "\(group)|\(pr.url)", group: nil, count: 0, pr: pr, repoLabel: labels[pr.repo] ?? pr.repo, state: prState(pr), updated: parseTimestamp(pr.updatedAt) ?? .distantPast)
  }
}

nonisolated extension PullSort {
  func comparator(ascending: Bool) -> KeyPathComparator<PullRow> {
    let order: SortOrder = ascending ? .forward : .reverse
    switch self {
    case .updated: return KeyPathComparator(\PullRow.updated, order: order)
    case .number: return KeyPathComparator(\PullRow.number, order: order)
    case .title: return KeyPathComparator(\PullRow.title, order: order)
    case .repository: return KeyPathComparator(\PullRow.repoLabel, order: order)
    case .review: return KeyPathComparator(\PullRow.stateRank, order: order)
    case .checks: return KeyPathComparator(\PullRow.checksRank, order: order)
    }
  }

  init?(_ comparator: KeyPathComparator<PullRow>) {
    let path = comparator.keyPath
    if path == \PullRow.updated { self = .updated }
    else if path == \PullRow.number { self = .number }
    else if path == \PullRow.title { self = .title }
    else if path == \PullRow.repoLabel { self = .repository }
    else if path == \PullRow.stateRank { self = .review }
    else if path == \PullRow.checksRank { self = .checks }
    else { return nil }
  }
}

import Foundation
import GitAtlasKit

// The columns the inbox can be ordered by.
enum InboxSort: String, CaseIterable {
  case updated, unread, type, repository, subject, reason
}

// One line of the inbox table: a group heading or a notification, with the values the columns sort by.
nonisolated struct InboxRow: Identifiable, Hashable, Sendable {
  let id: String
  let group: String?
  let count: Int
  let item: GithubNotification?
  let repoLabel: String
  let reason: String
  let updated: Date

  var isGroup: Bool { group != nil }
  var subject: String { group ?? item?.title ?? "" }
  var unreadRank: Int { item?.unread == true ? 0 : 1 }
  var type: String { item?.subjectType ?? "" }

  static func == (left: InboxRow, right: InboxRow) -> Bool { left.id == right.id }
  func hash(into hasher: inout Hasher) { hasher.combine(id) }

  static func heading(_ title: String, count: Int) -> InboxRow {
    InboxRow(id: "group:\(title)", group: title, count: count, item: nil, repoLabel: "", reason: "", updated: .distantPast)
  }

  static func thread(_ item: GithubNotification, labels: [String: String], reason: String) -> InboxRow {
    InboxRow(id: item.id, group: nil, count: 0, item: item, repoLabel: labels[item.repo] ?? item.repo, reason: reason, updated: parseTimestamp(item.updatedAt) ?? .distantPast)
  }

  // The day groups of the All tab, newest first.
  static let buckets = [String(localized: "Today"), String(localized: "Yesterday"), String(localized: "This week"), String(localized: "Older")]

  static func bucket(of date: Date, now: Date, calendar: Calendar = .current) -> String {
    let today = calendar.startOfDay(for: now)
    if date >= today { return String(localized: "Today") }
    if date >= calendar.date(byAdding: .day, value: -1, to: today) ?? today { return String(localized: "Yesterday") }
    if date >= calendar.date(byAdding: .day, value: -6, to: today) ?? today { return String(localized: "This week") }
    return String(localized: "Older")
  }
}

nonisolated extension InboxSort {
  func comparator(ascending: Bool) -> KeyPathComparator<InboxRow> {
    let order: SortOrder = ascending ? .forward : .reverse
    switch self {
    case .updated: return KeyPathComparator(\InboxRow.updated, order: order)
    case .unread: return KeyPathComparator(\InboxRow.unreadRank, order: order)
    case .type: return KeyPathComparator(\InboxRow.type, order: order)
    case .repository: return KeyPathComparator(\InboxRow.repoLabel, order: order)
    case .subject: return KeyPathComparator(\InboxRow.subject, order: order)
    case .reason: return KeyPathComparator(\InboxRow.reason, order: order)
    }
  }

  init?(_ comparator: KeyPathComparator<InboxRow>) {
    let path = comparator.keyPath
    if path == \InboxRow.updated { self = .updated }
    else if path == \InboxRow.unreadRank { self = .unread }
    else if path == \InboxRow.type { self = .type }
    else if path == \InboxRow.repoLabel { self = .repository }
    else if path == \InboxRow.subject { self = .subject }
    else if path == \InboxRow.reason { self = .reason }
    else { return nil }
  }
}

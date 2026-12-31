import Foundation

enum PullsScope: String, CaseIterable, Hashable {
  case needsYou = "Needs you"
  case mine = "Mine"
  case drafts = "Drafts"
  case allOpen = "All open"

  var title: String {
    switch self {
    case .needsYou: String(localized: "Needs you")
    case .mine: String(localized: "Mine")
    case .drafts: String(localized: "Drafts")
    case .allOpen: String(localized: "All open")
    }
  }

  var icon: String {
    switch self {
    case .needsYou: "bell.badge"
    case .mine: "person"
    case .drafts: "pencil.line"
    case .allOpen: "list.bullet"
    }
  }
}

enum InboxTab: String, CaseIterable, Hashable {
  case unread = "Unread"
  case all = "All"
  case participating = "Participating"

  var title: String {
    switch self {
    case .unread: String(localized: "Unread")
    case .all: String(localized: "All")
    case .participating: String(localized: "Participating")
    }
  }
}

// What the window shows: a repository's git views, the pull requests, or the inbox.
enum Place: Hashable {
  case git
  case pulls(PullsScope)
  case inbox(InboxTab)
}

import GitAtlasKit
import SwiftUI

// Fetch, Pull and Push for the open repository. Pull and Push show how far behind or ahead the branch is.
struct SyncToolbar: ToolbarContent {
  let repo: RepoModel
  let words: Bool

  var body: some ToolbarContent {
    ToolbarItemGroup(placement: .primaryAction) {
      button(String(localized: "Fetch"), symbol: "arrow.triangle.2.circlepath", count: 0, help: String(localized: "Fetch every remote and drop the remote branches deleted there")) { await repo.fetch() }
      button(String(localized: "Pull"), symbol: "arrow.down", count: repo.status?.behind ?? 0, help: String(localized: "Pull the current branch from its upstream")) { await repo.pull() }
      button(String(localized: "Push"), symbol: "arrow.up", count: repo.status?.ahead ?? 0, help: String(localized: "Push the current branch, or publish it if it has no upstream")) { await repo.push() }
    }
  }

  private func button(_ title: String, symbol: String, count: Int, help: String, action: @escaping () async -> Void) -> some View {
    Button { Task { await action() } } label: {
      HStack(spacing: 4) {
        Image(systemName: symbol)
        if words { Text(title) }
        if count > 0 { Text("\(count)").font(.system(size: 11, weight: .semibold)).monospacedDigit() }
      }
    }
    .disabled(repo.running != nil)
    .help(help)
    .accessibilityLabel(count > 0 ? "\(title), \(count)" : title)
    // The system toolbar keeps a button's first size, so a button with or without its word is a new one.
    .id(words)
  }
}

// How much of the top bar fits in the column beside the sidebar. A long status line beside too many words would push buttons
// into the toolbar's overflow menu.
nonisolated enum ToolbarRoom {
  case tight, icons, words, all

  init(width: CGFloat) { self = width >= 1380 ? .all : width >= 1050 ? .words : width >= 920 ? .icons : .tight }
  var words: Bool { self == .words || self == .all }
  var shortStatus: Bool { self == .words || self == .tight }
}

// A name cut in the middle, where the start and the end tell branches apart.
func middleCut(_ name: String, _ limit: Int) -> String {
  name.count <= limit ? name : "\(name.prefix((limit - 1) / 2))…\(name.suffix(limit / 2))"
}

// An icon with its word beside it while the window has room, else the icon alone.
struct ToolbarWords: LabelStyle {
  let shown: Bool

  func makeBody(configuration: Configuration) -> some View {
    HStack(spacing: 4) {
      configuration.icon
      if shown { configuration.title }
    }
  }
}

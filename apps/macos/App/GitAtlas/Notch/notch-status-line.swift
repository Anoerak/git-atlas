import GitAtlasKit
import SwiftUI

// The line under the camera row: what the tab's list is about, as in the window's toolbar.
struct NotchStatusLine: View {
  let model: NotchModel
  @Environment(AppModel.self) private var app

  var body: some View {
    Group {
      switch model.tab {
      case .graph: if let repo = app.current { NotchRepoLine(repo: repo) }
      case .changes: if let repo = app.current { NotchChangesLine(repo: repo) }
      case .pulls: if app.github.isSignedIn { pulls }
      case .inbox: if app.github.isSignedIn { inbox }
      }
    }
    .frame(maxWidth: .infinity, minHeight: 26, maxHeight: 26, alignment: .leading)
    .padding(.horizontal, 12)
  }

  private var pulls: some View {
    let summary = app.github.summary
    return HStack(spacing: 8) {
      Text("\(summary.needYou) need you").fontWeight(.semibold).foregroundStyle(.primary)
      if summary.failing > 0 { Dot(); Text(String(localized: "\(summary.failing) of yours are failing")).foregroundStyle(Theme.failing) }
      if summary.changesRequested > 0 { Dot(); Text(String(localized: "\(summary.changesRequested) have changes requested")).foregroundStyle(Theme.running) }
      Dot(); Text(Format.refreshed(app.github.pullsRefreshed))
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1)
  }

  private var inbox: some View {
    let summary = app.github.inboxSummary
    return HStack(spacing: 8) {
      Text("\(summary.unread) unread").fontWeight(.semibold).foregroundStyle(.primary)
      Dot(); Text(Format.notifications(summary.total))
      if summary.reviewRequested > 0 { Dot(); Text("\(summary.reviewRequested) review requested").foregroundStyle(Theme.running) }
      if summary.ciFailures > 0 { Dot(); Text(String(localized: "\(summary.ciFailures) CI failures")).foregroundStyle(Theme.failing) }
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1)
  }
}

// The bottom line: the selected item and the keys that work. Keys need a click first, which pins the panel and gives it the keyboard.
struct NotchFooter: View {
  let model: NotchModel
  @Environment(AppModel.self) private var app

  var body: some View {
    HStack(spacing: 8) {
      selection
      Spacer(minLength: 8)
      Text(hints).foregroundStyle(Theme.faint)
    }
    .font(.system(size: 11.5)).lineLimit(1)
    .padding(.horizontal, 12).frame(height: 28)
    .overlay(alignment: .top) { Theme.ink(0.08).frame(height: 1) }
  }

  @ViewBuilder private var selection: some View {
    if model.tab == .graph, let repo = app.current, let hash = repo.selectedHash, let row = repo.graph?.rows.first(where: { $0.hash == hash }), row.wip == nil {
      Text(shortHash(hash)).font(Theme.mono).foregroundStyle(Theme.faint)
      Text(row.subject).foregroundStyle(Theme.secondary)
    }
  }

  private var hints: String {
    switch model.tab {
    case .graph, .pulls: String(localized: "↑↓ move  ·  ⏎ open in window  ·  esc close")
    case .changes: String(localized: "⌘↵ commit  ·  esc close")
    case .inbox: String(localized: "↑↓ move  ·  ⏎ open on GitHub  ·  esc close")
    }
  }
}

// Under the Graph tab: what the chip does not say. The repository and the branch are in the chip.
struct NotchRepoLine: View {
  let repo: RepoModel

  var body: some View {
    HStack(spacing: 8) {
      if let status = repo.status {
        Text(repo.changeCount == 0 ? String(localized: "No changes") : Format.changes(repo.changeCount)).fontWeight(.semibold).foregroundStyle(.primary)
        if status.ahead > 0 { Dot(); Text("↑\(status.ahead) to push").foregroundStyle(Theme.passing) }
        if status.behind > 0 { Dot(); Text("↓\(status.behind) behind").foregroundStyle(Theme.running) }
        if let operation = status.operation { Dot(); Text(operation.underWay).foregroundStyle(Theme.running) }
        Dot(); Text(Format.fetched(status.fetchedAt))
      }
      if let failure = repo.failure { Dot(); Text(failure).foregroundStyle(Theme.failing).lineLimit(1) }
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1)
  }
}

// Under the Changes tab: how the changes divide, as in the approved board.
struct NotchChangesLine: View {
  let repo: RepoModel

  var body: some View {
    HStack(spacing: 8) {
      if let status = repo.status {
        Text(repo.changeCount == 0 ? String(localized: "Working tree clean") : Format.changes(repo.changeCount)).fontWeight(.semibold).foregroundStyle(.primary)
        let parts = [(status.conflicted.count, String(localized: "\(status.conflicted.count) in conflict")), (status.staged.count, String(localized: "\(status.staged.count) staged")),
                     (status.changed.count, String(localized: "\(status.changed.count) not staged")), (status.untracked.count, String(localized: "\(status.untracked.count) untracked"))].filter { $0.0 > 0 }.map(\.1)
        if !parts.isEmpty { Text(parts.joined(separator: ", ")) }
        if let running = repo.running { Dot(); Text("\(running)…").foregroundStyle(Theme.running) }
      }
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1)
  }
}

private extension OperationKind {
  var underWay: String {
    switch self {
    case .merge: String(localized: "merge in progress")
    case .rebase: String(localized: "rebase in progress")
    case .cherryPick: String(localized: "cherry-pick in progress")
    case .revert: String(localized: "revert in progress")
    }
  }
}

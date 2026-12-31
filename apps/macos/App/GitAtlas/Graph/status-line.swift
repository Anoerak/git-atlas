import GitAtlasKit
import SwiftUI

// Where you are and how far from the remote, in the middle of the toolbar. Same line in Graph and Changes.
struct StatusLine: View {
  let repo: RepoModel
  // The toolbar needs the room for its buttons, so the line leaves out the repository and the last fetch.
  var short = false

  var body: some View {
    ViewThatFits(in: .horizontal) {
      if !short { line(full: true) }
      line(full: false)
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1)
    .padding(.horizontal, 16)
  }

  // The short form drops the repository name and the fetch age when the toolbar is narrow.
  private func line(full: Bool) -> some View {
    HStack(spacing: 8) {
      if full { Text(repo.name).fontWeight(.semibold).foregroundStyle(.primary) }
      if let status = repo.status {
        if full { Dot() }
        Text(middleCut(branch(status), 36)).fontWeight(.semibold).foregroundStyle(.primary).help(branch(status))
        if status.ahead > 0 { Text("↑\(status.ahead)").foregroundStyle(Theme.passing) }
        if status.behind > 0 { Text("↓\(status.behind)").foregroundStyle(Theme.running) }
        if let operation = status.operation { Dot(); Text(label(operation)).foregroundStyle(Theme.running) }
        Dot()
        Text(repo.changeCount == 0 ? String(localized: "no changes") : Format.changes(repo.changeCount))
        if full { Dot(); Text(Format.fetched(status.fetchedAt)) }
      }
      if let failure = repo.failure { Dot(); Text(failure).foregroundStyle(Theme.failing).frame(maxWidth: 240) }
    }
    .fixedSize()
  }

  private func branch(_ status: StatusData) -> String {
    if let name = status.branch { return name }
    return status.headHash.map { String(localized: "detached at \(shortHash($0))") } ?? String(localized: "no commits yet")
  }

  private func label(_ operation: OperationKind) -> String {
    switch operation {
    case .merge: String(localized: "merge in progress")
    case .rebase: String(localized: "rebase in progress")
    case .cherryPick: String(localized: "cherry-pick in progress")
    case .revert: String(localized: "revert in progress")
    }
  }
}

struct Dot: View {
  var body: some View { Circle().fill(Theme.ink(0.3)).frame(width: 3, height: 3) }
}

import GitAtlasKit
import SwiftUI

// Fetch, Pull and Push for the open repository. Pull and Push show how far behind or ahead the branch is.
struct SyncToolbar: ToolbarContent {
  let repo: RepoModel

  var body: some ToolbarContent {
    ToolbarItemGroup(placement: .primaryAction) {
      button("Fetch", symbol: "arrow.triangle.2.circlepath", count: 0, help: "Fetch every remote and drop the remote branches deleted there") { await repo.fetch() }
      button("Pull", symbol: "arrow.down", count: repo.status?.behind ?? 0, help: "Pull the current branch from its upstream") { await repo.pull() }
      button("Push", symbol: "arrow.up", count: repo.status?.ahead ?? 0, help: "Push the current branch, or publish it if it has no upstream") { await repo.push() }
    }
  }

  private func button(_ title: String, symbol: String, count: Int, help: String, action: @escaping () async -> Void) -> some View {
    Button { Task { await action() } } label: {
      HStack(spacing: 3) {
        Image(systemName: symbol)
        if count > 0 { Text("\(count)").font(.system(size: 11, weight: .semibold)).monospacedDigit() }
      }
    }
    .disabled(repo.running != nil)
    .help(help)
    .accessibilityLabel(count > 0 ? "\(title), \(count)" : title)
  }
}

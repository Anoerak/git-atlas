import SwiftUI

// The two tools of the extension's Tools menu.
struct ToolsMenu: View {
  let repo: RepoModel

  var body: some View {
    Menu {
      Button("Undo and Reflog…") { Task { await repo.openReflog() } }
      Button("Branch Health…") { Task { await repo.openHealth() } }
    } label: {
      Label("Tools", systemImage: "wrench.and.screwdriver")
    }
    .help("Undo and reflog, branch health")
  }
}

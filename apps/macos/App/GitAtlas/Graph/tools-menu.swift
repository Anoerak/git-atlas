import SwiftUI

// The two tools of the extension's Tools menu, and Lost and Found.
struct ToolsMenu: View {
  let repo: RepoModel
  let words: Bool

  var body: some View {
    Menu {
      Button("Undo and Reflog…") { Task { await repo.openReflog() } }
      Button("Branch Health…") { Task { await repo.openHealth() } }
      Button("Lost and Found…") { Task { await repo.openLost() } }
    } label: {
      Label("Tools", systemImage: "wrench.and.screwdriver").labelStyle(ToolbarWords(shown: words))
    }
    .accessibilityLabel("Tools")
    .help("Undo and reflog, branch health, lost and found")
  }
}

import SwiftUI

// The two tools of the extension's Tools menu, Lost and Found and the settings.
struct ToolsMenu: View {
  let repo: RepoModel
  let words: Bool
  @Environment(\.openSettings) private var openSettings

  var body: some View {
    Menu {
      Button("Undo and Reflog…") { Task { await repo.openReflog() } }
      Button("Branch Health…") { Task { await repo.openHealth() } }
      Button("Lost and Found…") { Task { await repo.openLost() } }
      Button("Find Secrets…") { repo.openSecretSearch() }
      Button("Remove a File from History…") { repo.openRemoval() }
      Divider()
      Button("Settings…") { openSettings() }
    } label: {
      Label("Tools", systemImage: "wrench.and.screwdriver").labelStyle(ToolbarWords(shown: words))
    }
    .accessibilityLabel("Tools")
    .help("Undo and reflog, branch health, lost and found, settings")
  }
}

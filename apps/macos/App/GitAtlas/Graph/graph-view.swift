import GitAtlasKit
import SwiftUI

// The graph table with the selected commit in the inspector. The branch filter and search live in the toolbar.
struct GraphView: View {
  @Environment(AppModel.self) private var app
  @Bindable var repo: RepoModel
  @AppStorage("showCommitDetails", store: AppDefaults.store) private var inspecting = true

  var body: some View {
    Group {
      if repo.searchOpen {
        SearchView(repo: repo)
      } else if let graph = repo.graph {
        GraphTable(repo: repo, graph: graph)
      } else {
        Text(repo.failure ?? String(localized: "Reading the repository…")).foregroundStyle(.secondary).frame(maxWidth: .infinity, maxHeight: .infinity)
      }
    }
    .inspector(isPresented: $inspecting) {
      CommitDetails(view: repo.selected, open: openDiff, openPath: openPath).lookBackground(.surface).inspectorColumnWidth(min: 280, ideal: 320, max: 460)
    }
    .searchable(text: $repo.search, isPresented: $repo.searchOpen, placement: .toolbar, prompt: "Search the whole history")
    .onChange(of: repo.search) { _, _ in repo.searchSoon() }
    .onChange(of: repo.searchOpen) { _, open in if !open { repo.endSearch() } }
    .toolbar {
      ToolbarItem(placement: .navigation) { BranchMenu(repo: repo) }
      SyncToolbar(repo: repo, words: app.toolbarRoom.words)
      ToolbarItem(placement: .primaryAction) { ViewOptionsMenu(repo: repo, words: app.toolbarRoom.words).id(app.toolbarRoom.words) }
      ToolbarItem(placement: .primaryAction) { ToolsMenu(repo: repo, words: app.toolbarRoom.words).id(app.toolbarRoom.words) }
      ToolbarItem(placement: .primaryAction) {
        Button { inspecting.toggle() } label: { Label("Commit details", systemImage: "sidebar.trailing") }.help("Show or hide the commit details")
      }
    }
  }

  private func openDiff(_ file: FileChange) {
    guard let view = repo.selected else { return }
    Task { await repo.showDiff(.commit(hash: view.detail.hash, parent: view.detail.parents.first, file: file)) }
  }

  private var openPath: String? {
    guard case .commit(let hash, _, let file)? = repo.diffTarget, hash == repo.selected?.detail.hash else { return nil }
    return file.path
  }
}

import GitAtlasKit
import SwiftUI

enum ChangeGroupKind: String {
  case conflicted = "Conflicts"
  case staged = "Staged"
  case changed = "Changes"
  case untracked = "Untracked"

  var title: String {
    switch self {
    case .conflicted: String(localized: "Conflicts")
    case .staged: String(localized: "Staged")
    case .changed: String(localized: "Changes")
    case .untracked: String(localized: "Untracked")
    }
  }
}

struct Pick: Equatable {
  var kind: ChangeGroupKind
  var path: String
}

// Working changes in groups, with the commit card floating over the bottom of the list, or docked under it while the diff panel is open.
struct ChangesView: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  @State private var picked: Pick?

  var body: some View {
    list.safeAreaInset(edge: .bottom, spacing: 0) { CommitBox(repo: repo, docked: repo.diffTarget != nil) }
      .toolbar {
        SyncToolbar(repo: repo, words: app.toolbarRoom.words)
        ToolbarItem(placement: .primaryAction) { ToolsMenu(repo: repo, words: app.toolbarRoom.words).id(app.toolbarRoom.words) }
      }
  }

  private var list: some View {
    ScrollView {
      LazyVStack(spacing: 0, pinnedViews: [.sectionHeaders]) {
        if let status = repo.status {
          group(.conflicted, status.conflicted)
          group(.staged, status.staged)
          group(.changed, status.changed)
          group(.untracked, status.untracked)
          if repo.changeCount == 0 { Text("Nothing to commit. The working tree is clean.").foregroundStyle(.secondary).padding(14) }
        }
      }
    }
    .frame(maxWidth: .infinity)
    .focusable().focusEffectDisabled()
    .onChange(of: repo.diffTarget) { _, target in
      if let target, let kind = target.changeGroup { picked = Pick(kind: kind, path: target.file.path) }
    }
    .onKeyPress("s") { run(stage: true) }
    .onKeyPress("u") { run(stage: false) }
  }

  @ViewBuilder
  private func group(_ kind: ChangeGroupKind, _ files: [FileChange]) -> some View {
    if !files.isEmpty { ChangeGroupView(kind: kind, files: files, repo: repo, picked: $picked) }
  }

  // S stages and U unstages the picked file.
  private func run(stage: Bool) -> KeyPress.Result {
    guard let picked else { return .ignored }
    let staged = picked.kind == .staged
    guard staged != stage else { return .handled }
    Task { stage ? await repo.stage([picked.path]) : await repo.unstage(paths(of: picked)) }
    return .handled
  }

  private func paths(of pick: Pick) -> [String] {
    let old = repo.status?.staged.first { $0.path == pick.path }?.oldPath
    return [old, pick.path].compactMap { $0 }
  }
}

extension DiffTarget {
  // The group of the Changes list the file is in; nil for a commit's file.
  var changeGroup: ChangeGroupKind? {
    switch self {
    case .conflicted: .conflicted
    case .staged: .staged
    case .unstaged: .changed
    case .untracked: .untracked
    case .commit, .compare: nil
    }
  }
}

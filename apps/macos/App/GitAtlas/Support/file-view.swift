import GitAtlasKit
import SwiftUI

// A file list is a folder tree or a flat list, as in the VS Code extension. The tree is the default here.
enum FileViewMode: String {
  case list, tree
}

// Which folders are folded, as "scope|path" keys, one per line. A scope is one list, so a folder folded in one list stays open in another.
enum FoldedDirs {
  static func set(_ text: String) -> Set<String> { Set(text.split(separator: "\n").map(String.init)) }
  static func text(_ keys: Set<String>) -> String { keys.sorted().joined(separator: "\n") }
}

struct ScopedFiles {
  let scope: String
  let files: [FileChange]
}

// The List and Tree buttons of a file list's header, and a fold button while it is a tree that has folders.
struct FileViewTools: View {
  let lists: [ScopedFiles]
  @AppStorage(StoreKey.fileView, store: AppDefaults.store) private var mode = FileViewMode.tree.rawValue
  @AppStorage(StoreKey.collapsedDirs, store: AppDefaults.store) private var foldedText = ""

  private var keys: Set<String> {
    Set(lists.flatMap { list in dirPaths(buildFileTree(list.files)).map { dirKey(scope: list.scope, path: $0) } })
  }

  var body: some View {
    HStack(spacing: 2) {
      button("list.bullet", String(localized: "List view"), active: mode == FileViewMode.list.rawValue) { mode = FileViewMode.list.rawValue }
      button("list.bullet.indent", String(localized: "Tree view"), active: mode == FileViewMode.tree.rawValue) { mode = FileViewMode.tree.rawValue }
      if mode == FileViewMode.tree.rawValue, !keys.isEmpty {
        let all = keys.isSubset(of: FoldedDirs.set(foldedText))
        button(all ? "rectangle.expand.vertical" : "rectangle.compress.vertical", all ? String(localized: "Expand all folders") : String(localized: "Collapse all folders"), active: false) { foldAll(!all) }
      }
    }
  }

  private func foldAll(_ fold: Bool) {
    let rest = FoldedDirs.set(foldedText).subtracting(keys)
    foldedText = FoldedDirs.text(fold ? rest.union(keys) : rest)
  }

  private func button(_ symbol: String, _ help: String, active: Bool, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Image(systemName: symbol).font(.system(size: 11, weight: .medium)).frame(width: 22, height: 20)
        .background(active ? Theme.chip : .clear, in: RoundedRectangle(cornerRadius: 5))
    }
    .buttonStyle(.plain).help(help).accessibilityLabel(help).foregroundStyle(active ? Theme.strong : Theme.secondary)
  }
}

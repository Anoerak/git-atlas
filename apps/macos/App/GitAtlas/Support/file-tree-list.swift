import GitAtlasKit
import SwiftUI

enum Indent {
  static let base: CGFloat = 12
  static let step: CGFloat = 14
  // A file under a folder lines up with the folder's name, which starts after its chevron.
  static let chevron: CGFloat = 18
}

struct FolderAction {
  let symbol: String
  let help: String
  let run: () -> Void
}

// The rows of one file list: a flat list, or folders that fold and unfold with their files under them. The row of a file is built by the
// caller and gets its depth in the tree, nil in the flat list. The rows take the keyboard: arrows move, Return or Space opens a file or
// folds a folder, Left and Right fold and unfold.
struct FileTreeList<Row: View>: View {
  let files: [FileChange]
  let scope: String
  var rowHeight: CGFloat = 24
  // Space left of the first level: rows that sit in a padded pane need none.
  var inset = Indent.base
  var folderActions: ((DirNode) -> [FolderAction])? = nil
  var containsSelected: (DirNode) -> Bool = { _ in false }
  var onOpen: ((FileChange) -> Void)? = nil
  @ViewBuilder let row: (FileChange, Int?) -> Row
  @AppStorage(StoreKey.fileView, store: AppDefaults.store) private var mode = FileViewMode.tree.rawValue
  @AppStorage(StoreKey.collapsedDirs, store: AppDefaults.store) private var foldedText = ""
  @FocusState private var focused: String?

  private var folded: Set<String> { FoldedDirs.set(foldedText) }

  var body: some View {
    let open = folded
    if mode == FileViewMode.list.rawValue {
      let order = files.map { "f:" + $0.path }
      ForEach(Array(files.enumerated()), id: \.offset) { _, file in
        keyed(row(file, nil), id: "f:" + file.path, order: order, dir: nil, file: file)
      }
    } else {
      let trees = visibleRows(buildFileTree(files), isFolded: { open.contains(dirKey(scope: scope, path: $0.path)) })
      let order = trees.map { tree -> String in
        switch tree.node {
        case .dir(let dir): "d:" + dir.path
        case .file(let file): "f:" + file.file.path
        }
      }
      ForEach(trees) { tree in
        switch tree.node {
        case .dir(let dir):
          let key = dirKey(scope: scope, path: dir.path)
          keyed(FolderRow(dir: dir, depth: tree.depth, inset: inset, folded: open.contains(key), selected: open.contains(key) && containsSelected(dir), height: rowHeight,
                          actions: folderActions?(dir) ?? [], toggle: { toggle(key) }, foldAll: { foldAll($0) }),
                id: "d:" + dir.path, order: order, dir: (key, open.contains(key)), file: nil)
        case .file(let file):
          keyed(row(file.file, tree.depth), id: "f:" + file.file.path, order: order, dir: nil, file: file.file)
        }
      }
    }
  }

  private func keyed<V: View>(_ view: V, id: String, order: [String], dir: (key: String, folded: Bool)?, file: FileChange?) -> some View {
    view
      .focusable().focusEffectDisabled()
      .focused($focused, equals: id)
      .overlay {
        if focused == id { RoundedRectangle(cornerRadius: 5).strokeBorder(Color.accentColor.opacity(0.75), lineWidth: 1.5).padding(.horizontal, 2).allowsHitTesting(false) }
      }
      .onKeyPress(.downArrow) { step(1, from: id, in: order) }
      .onKeyPress(.upArrow) { step(-1, from: id, in: order) }
      .onKeyPress(.rightArrow) { fold(dir, to: false) }
      .onKeyPress(.leftArrow) { fold(dir, to: true) }
      .onKeyPress(keys: [.return, .space]) { _ in activate(dir: dir, file: file) }
  }

  private func step(_ delta: Int, from id: String, in order: [String]) -> KeyPress.Result {
    guard let index = order.firstIndex(of: id), order.indices.contains(index + delta) else { return .ignored }
    focused = order[index + delta]
    return .handled
  }

  private func fold(_ dir: (key: String, folded: Bool)?, to folded: Bool) -> KeyPress.Result {
    guard let dir, dir.folded != folded else { return .ignored }
    toggle(dir.key)
    return .handled
  }

  private func activate(dir: (key: String, folded: Bool)?, file: FileChange?) -> KeyPress.Result {
    if let dir { toggle(dir.key); return .handled }
    if let file, let onOpen { onOpen(file); return .handled }
    return .ignored
  }

  private func toggle(_ key: String) {
    var keys = folded
    if keys.remove(key) == nil { keys.insert(key) }
    foldedText = FoldedDirs.text(keys)
  }

  private func foldAll(_ fold: Bool) {
    let all = Set(dirPaths(buildFileTree(files)).map { dirKey(scope: scope, path: $0) })
    let rest = folded.subtracting(all)
    foldedText = FoldedDirs.text(fold ? rest.union(all) : rest)
  }
}

struct FolderRow: View {
  let dir: DirNode
  let depth: Int
  let inset: CGFloat
  let folded: Bool
  let selected: Bool
  let height: CGFloat
  let actions: [FolderAction]
  let toggle: () -> Void
  let foldAll: (Bool) -> Void
  @State private var hovering = false

  var body: some View {
    HStack(spacing: 6) {
      Image(systemName: folded ? "chevron.right" : "chevron.down").font(.system(size: 9, weight: .semibold)).frame(width: 12).foregroundStyle(Theme.muted)
      Text(dir.name).lineLimit(1).truncationMode(.head).layoutPriority(1)
      CountBadge(count: dir.fileIndexes.count)
      Spacer(minLength: 4)
      // A folded folder shows its totals, since its files are out of sight.
      if folded { LineStats(additions: dir.additions, deletions: dir.deletions) }
      ForEach(actions, id: \.help) { action in
        Button(action: action.run) {
          Image(systemName: action.symbol).font(.system(size: 10, weight: .bold)).frame(width: 22, height: 22).glassEffect(.regular.interactive(), in: Circle())
        }
        .buttonStyle(.plain).help(action.help).accessibilityLabel(action.help).opacity(hovering ? 1 : 0)
      }
    }
    .padding(.leading, inset + CGFloat(depth) * Indent.step).padding(.trailing, inset)
    .frame(height: height)
    .background(selected ? Theme.rowSelected : (hovering ? Theme.hover : .clear), ignoresSafeAreaEdges: [])
    .contentShape(Rectangle())
    .onHover { hovering = $0 }
    .onTapGesture(perform: toggle)
    .help(dir.path)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(folded ? "\(dir.name), folder, \(dir.fileIndexes.count) files, collapsed" : "\(dir.name), folder, \(dir.fileIndexes.count) files, expanded")
    .accessibilityAddTraits(.isButton)
    .accessibilityAction(.default, toggle)
    .accessibilityActions { ForEach(actions, id: \.help) { Button($0.help, action: $0.run) } }
    .contextMenu {
      Button(folded ? "Expand Folder" : "Collapse Folder", action: toggle)
      if !actions.isEmpty {
        Divider()
        ForEach(actions, id: \.help) { Button($0.help, action: $0.run) }
      }
      Divider()
      Button("Collapse All Folders") { foldAll(true) }
      Button("Expand All Folders") { foldAll(false) }
    }
  }
}

// A file row of a list in a padded pane, such as an inspector: the flat list shows each file's folder after its name, the tree indents it.
struct InspectorFileRow: View {
  let file: FileChange
  let depth: Int?
  // Set when a click opens the file's diff; the row whose diff is open is highlighted.
  var open: ((FileChange) -> Void)? = nil
  var isOpen = false

  var body: some View {
    FileLine(file: file, showFolder: depth == nil)
      .padding(.leading, depth.map { CGFloat($0) * Indent.step + Indent.chevron } ?? 0)
      .background(isOpen ? Theme.rowSelected : .clear, ignoresSafeAreaEdges: [])
      .contentShape(Rectangle())
      .onTapGesture { open?(file) }
      .accessibilityElement(children: .ignore)
      .accessibilityLabel(file.spoken)
      .accessibilityAddTraits(open == nil ? [] : .isButton)
      .accessibilityAddTraits(isOpen ? .isSelected : [])
      .accessibilityAction { open?(file) }
  }
}

extension FileChange {
  // What VoiceOver reads for a file row: the letter and the two numbers on screen are not words.
  var spoken: String {
    let word: String
    switch status {
    case .M: word = "modified"
    case .A: word = "added"
    case .D: word = "deleted"
    case .R: word = "renamed"
    case .C: word = "copied"
    case .T: word = String(localized: "type changed")
    case .U: word = String(localized: "conflict")
    case .X: word = "changed"
    }
    var text = "\(path), \(word)"
    if let additions { text += String(localized: ", \(additions) lines added") }
    if let deletions { text += String(localized: ", \(deletions) removed") }
    return text
  }
}

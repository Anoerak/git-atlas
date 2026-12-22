import Foundation

// A change list as a folder tree, as the VS Code extension builds it: folders first, then files, each by name; a folder that holds
// only one folder reads as one row ("src/rate-limit"), except at the top.
public struct FileNode: Equatable, Sendable {
  public var file: FileChange
  // Position of the file in the list the tree was built from.
  public var index: Int
}

public struct DirNode: Equatable, Sendable {
  public var name: String
  // Path of the deepest folder of the chain, with a trailing slash.
  public var path: String
  public var children: [TreeNode]
  // Every file below, in tree order.
  public var fileIndexes: [Int]
  // Nil when no file below has line counts (binary files).
  public var additions: Int?
  public var deletions: Int?
}

public enum TreeNode: Equatable, Sendable {
  case dir(DirNode)
  case file(FileNode)
}

public struct TreeRow: Equatable, Sendable, Identifiable {
  public var node: TreeNode
  public var depth: Int

  public var id: String {
    switch node {
    case .dir(let dir): "d:" + dir.path
    case .file(let file): "f:\(file.index)"
    }
  }
}

private final class Draft {
  let name: String
  let path: String
  // In the order they first appear, which breaks ties between folders that only differ in case.
  var dirs: [Draft] = []
  var byName: [String: Draft] = [:]
  var files: [FileNode] = []

  init(name: String, path: String) {
    self.name = name
    self.path = path
  }
}

private func name(of path: String) -> String { path.lastIndex(of: "/").map { String(path[path.index(after: $0)...]) } ?? path }

// Numbers count as numbers, case and accents do not matter, and equal names keep their order.
private func sorted<T>(_ items: [T], by key: (T) -> String) -> [T] {
  let locale = Locale(identifier: "en")
  return items.enumerated().sorted { a, b in
    switch key(a.element).compare(key(b.element), options: [.numeric, .caseInsensitive, .diacriticInsensitive], range: nil, locale: locale) {
    case .orderedAscending: true
    case .orderedDescending: false
    case .orderedSame: a.offset < b.offset
    }
  }.map(\.element)
}

private func sum(_ values: [Int?]) -> Int? {
  let counted = values.compactMap { $0 }
  return counted.isEmpty ? nil : counted.reduce(0, +)
}

private func children(of draft: Draft) -> [TreeNode] {
  let dirs = sorted(draft.dirs.map(finish), by: \.name).map(TreeNode.dir)
  let files = sorted(draft.files, by: { name(of: $0.file.path) }).map(TreeNode.file)
  return dirs + files
}

private func finish(_ draft: Draft) -> DirNode {
  let nodes = children(of: draft)
  if nodes.count == 1, case .dir(var only) = nodes[0] {
    only.name = "\(draft.name)/\(only.name)"
    return only
  }
  var indexes: [Int] = []
  var added: [Int?] = []
  var removed: [Int?] = []
  for node in nodes {
    switch node {
    case .dir(let dir):
      indexes += dir.fileIndexes
      added.append(dir.additions)
      removed.append(dir.deletions)
    case .file(let file):
      indexes.append(file.index)
      added.append(file.file.additions)
      removed.append(file.file.deletions)
    }
  }
  return DirNode(name: draft.name, path: draft.path, children: nodes, fileIndexes: indexes, additions: sum(added), deletions: sum(removed))
}

public func buildFileTree(_ files: [FileChange]) -> [TreeNode] {
  let root = Draft(name: "", path: "")
  for (index, file) in files.enumerated() {
    var at = root
    var path = ""
    for part in file.path.split(separator: "/", omittingEmptySubsequences: false).dropLast() {
      path += "\(part)/"
      let key = String(part)
      if let next = at.byName[key] {
        at = next
      } else {
        let next = Draft(name: key, path: path)
        at.byName[key] = next
        at.dirs.append(next)
        at = next
      }
    }
    at.files.append(FileNode(file: file, index: index))
  }
  return children(of: root)
}

// The rows to draw: everything, except what sits inside a folded folder.
public func visibleRows(_ nodes: [TreeNode], isFolded: (DirNode) -> Bool, depth: Int = 0) -> [TreeRow] {
  nodes.flatMap { node -> [TreeRow] in
    guard case .dir(let dir) = node else { return [TreeRow(node: node, depth: depth)] }
    return [TreeRow(node: node, depth: depth)] + (isFolded(dir) ? [] : visibleRows(dir.children, isFolded: isFolded, depth: depth + 1))
  }
}

public func dirPaths(_ nodes: [TreeNode]) -> [String] {
  nodes.flatMap { node -> [String] in
    guard case .dir(let dir) = node else { return [] }
    return [dir.path] + dirPaths(dir.children)
  }
}

// Folders are told apart per list, so a folder folded in one commit stays open in another list.
public func dirKey(scope: String, path: String) -> String { "\(scope)|\(path)" }

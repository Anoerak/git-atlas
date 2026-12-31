import Foundation

// Ref names as a tree: a name is cut at its slashes, and each part above the last is a folder. Ported from the Linux app.
public struct RefTreeLine: Equatable, Sendable, Identifiable {
  public enum Item: Equatable, Sendable {
    // `count` is how many names are below the folder.
    case folder(path: String, count: Int)
    // `index` is the place of the name in the list the tree was made from.
    case name(index: Int)
  }

  public var item: Item
  public var label: String
  public var depth: Int

  public var id: String {
    switch item {
    case .folder(let path, _): "folder:\(path)"
    case .name(let index): "name:\(index)"
    }
  }

  public init(item: Item, label: String, depth: Int) {
    self.item = item
    self.label = label
    self.depth = depth
  }
}

private final class RefNode {
  var folders: [String: RefNode] = [:]
  var leaves: [(label: String, index: Int)] = []
  var count: Int { leaves.count + folders.values.reduce(0) { $0 + $1.count } }

  // Without regard to case, and the same way every time for names that differ only in it.
  private static func before(_ a: String, _ b: String) -> Bool { (a.lowercased(), a) < (b.lowercased(), b) }

  func lines(under parent: String, depth: Int, closed: Set<String>, into out: inout [RefTreeLine]) {
    for label in folders.keys.sorted(by: Self.before) {
      guard let node = folders[label] else { continue }
      let path = parent.isEmpty ? label : "\(parent)/\(label)"
      out.append(RefTreeLine(item: .folder(path: path, count: node.count), label: label, depth: depth))
      if !closed.contains(path) { node.lines(under: path, depth: depth + 1, closed: closed, into: &out) }
    }
    for leaf in leaves.sorted(by: { Self.before($0.label, $1.label) }) {
      out.append(RefTreeLine(item: .name(index: leaf.index), label: leaf.label, depth: depth))
    }
  }
}

// The lines in the order they show: at each level the folders, then the names. What is under a closed folder is left out.
public func refTree(_ names: [String], closed: Set<String> = []) -> [RefTreeLine] {
  let root = RefNode()
  for (index, name) in names.enumerated() {
    var parts = name.split(separator: "/").map(String.init)
    guard let label = parts.popLast() else {
      root.leaves.append((name, index))
      continue
    }
    var node = root
    for part in parts {
      let next = node.folders[part] ?? RefNode()
      node.folders[part] = next
      node = next
    }
    node.leaves.append((label, index))
  }
  var lines: [RefTreeLine] = []
  root.lines(under: "", depth: 0, closed: closed, into: &lines)
  return lines
}

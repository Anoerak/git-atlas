import CryptoKit
import Foundation
import zlib

// Git objects changed and written back byte for byte, so that what holds nothing to remove keeps its id.

enum ObjectHash: String, Sendable {
  case sha1, sha256

  var size: Int { self == .sha1 ? 20 : 32 }

  func id(_ type: String, _ content: [UInt8]) -> String {
    let header = Array("\(type) \(content.count)\0".utf8)
    switch self {
    case .sha1:
      var hash = Insecure.SHA1()
      hash.update(data: header)
      hash.update(data: content)
      return hexString(hash.finalize())
    case .sha256:
      var hash = SHA256()
      hash.update(data: header)
      hash.update(data: content)
      return hexString(hash.finalize())
    }
  }
}

func hexString(_ bytes: some Sequence<UInt8>) -> String {
  let digits = Array("0123456789abcdef".utf8)
  var out: [UInt8] = []
  for byte in bytes {
    out.append(digits[Int(byte >> 4)])
    out.append(digits[Int(byte & 15)])
  }
  return String(decoding: out, as: UTF8.self)
}

private func rawBytes(_ hex: String) -> [UInt8] {
  let digits = Array(hex.utf8)
  func value(_ digit: UInt8) -> UInt8 { digit <= 57 ? digit &- 48 : (digit | 32) &- 87 }
  return stride(from: 0, to: digits.count - 1, by: 2).map { value(digits[$0]) << 4 | value(digits[$0 + 1]) }
}

// The files to take out, by the folders they are in.
struct PathTree: Sendable {
  let prefix: String
  private(set) var files: Set<[UInt8]> = []
  private(set) var folders: [[UInt8]: PathTree] = [:]

  init(_ paths: [String]) {
    prefix = ""
    for path in paths { add(path.utf8.split(separator: UInt8(ascii: "/")).map(Array.init)[...]) }
  }

  private init(prefix: String) { self.prefix = prefix }

  private mutating func add(_ parts: ArraySlice<[UInt8]>) {
    guard let name = parts.first else { return }
    if parts.count == 1 {
      files.insert(name)
    } else {
      folders[name, default: PathTree(prefix: prefix + String(decoding: name, as: UTF8.self) + "/")].add(parts.dropFirst())
    }
  }
}

struct TreeEntry {
  let range: Range<Int>
  let isFolder: Bool
  let name: [UInt8]
  let id: String
}

// nil for a tree that cannot be read to its end, so that nothing of it is ever dropped unnoticed.
func treeEntries(_ tree: [UInt8], idSize: Int) -> [TreeEntry]? {
  var entries: [TreeEntry] = []
  var at = 0
  while at < tree.count {
    guard let space = tree[at...].firstIndex(of: 32), let nul = tree[space...].firstIndex(of: 0), nul + idSize < tree.count else { return nil }
    let end = nul + 1 + idSize
    entries.append(TreeEntry(
      range: at..<end, isFolder: tree[at..<space].elementsEqual("40000".utf8),
      name: Array(tree[(space + 1)..<nul]), id: hexString(tree[(nul + 1)..<end])))
    at = end
  }
  return entries
}

// Rebuilds trees without the files. Every tree it reads must be in `trees`.
struct TreePruner {
  let hash: ObjectHash
  let trees: [String: [UInt8]]
  private(set) var made: [String: [UInt8]] = [:]
  private(set) var removed: Set<String> = []
  private var done: [String: String?] = [:]

  init(hash: ObjectHash, trees: [String: [UInt8]]) {
    self.hash = hash
    self.trees = trees
  }

  // The tree's id without the files: the same id when it has none of them, nil when nothing is left in it.
  mutating func prune(_ id: String, _ remove: PathTree) throws -> String? {
    let key = "\(id) \(remove.prefix)"
    if let known = done[key] { return known }
    guard let content = trees[id], let entries = treeEntries(content, idSize: hash.size) else {
      throw ActionRefused(message: String(localized: "A folder in the history cannot be read, so nothing was changed.", bundle: .module))
    }
    var kept: [UInt8] = []
    var changed = false
    for entry in entries {
      if !entry.isFolder, remove.files.contains(entry.name) {
        removed.insert(entry.id)
        changed = true
        continue
      }
      if entry.isFolder, let below = remove.folders[entry.name] {
        let now = try prune(entry.id, below)
        if now != entry.id {
          changed = true
          if let now { kept += content[entry.range].dropLast(hash.size) + rawBytes(now) }
          continue
        }
      }
      kept += content[entry.range]
    }
    var result: String? = id
    if changed {
      if kept.isEmpty {
        result = nil
      } else {
        let new = hash.id("tree", kept)
        made[new] = kept
        result = new
      }
    }
    done[key] = result
    return result
  }
}

struct CommitHead {
  let tree: String
  let parents: [String]
  let signed: Bool
}

// The header lines of a commit or tag, without their line ends, and where the message starts.
private func headerLines(_ content: [UInt8]) -> (lines: [ArraySlice<UInt8>], rest: ArraySlice<UInt8>) {
  var lines: [ArraySlice<UInt8>] = []
  var at = 0
  while at < content.count, content[at] != 10 {
    let end = content[at...].firstIndex(of: 10) ?? content.count
    lines.append(content[at..<end])
    at = end + 1
  }
  return (lines, content[min(at, content.count)...])
}

private func value(_ line: ArraySlice<UInt8>, of name: String) -> String? {
  line.starts(with: (name + " ").utf8) ? String(decoding: line.dropFirst(name.utf8.count + 1), as: UTF8.self) : nil
}

private let signatureHeaders = ["gpgsig", "gpgsig-sha256"]

func readCommit(_ content: [UInt8]) -> CommitHead? {
  let lines = headerLines(content).lines
  guard let tree = lines.first.flatMap({ value($0, of: "tree") }) else { return nil }
  let signed = lines.contains { line in signatureHeaders.contains { value(line, of: $0) != nil } }
  return CommitHead(tree: tree, parents: lines.compactMap { value($0, of: "parent") }, signed: signed)
}

// The same commit on another tree and other parents. What signed the old one, or a merged tag of an old parent, no longer
// holds, so it goes.
func rewrittenCommit(_ content: [UInt8], tree: String, parents: [String]) -> [UInt8] {
  let (lines, rest) = headerLines(content)
  var out: [UInt8] = []
  var next = parents[...]
  var dropping = false
  for line in lines {
    if line.first == 32 {
      if !dropping { out += line + [10] }
      continue
    }
    dropping = (signatureHeaders + ["mergetag"]).contains { value(line, of: $0) != nil }
    if dropping { continue }
    if value(line, of: "tree") != nil {
      out += Array("tree \(tree)\n".utf8)
    } else if value(line, of: "parent") != nil, let parent = next.popFirst() {
      out += Array("parent \(parent)\n".utf8)
    } else {
      out += line + [10]
    }
  }
  return out + rest
}

func readTag(_ content: [UInt8]) -> (object: String, type: String)? {
  let lines = headerLines(content).lines
  guard let object = lines.first.flatMap({ value($0, of: "object") }), let type = lines.dropFirst().first.flatMap({ value($0, of: "type") }) else { return nil }
  return (object, type)
}

private let signatureStarts = ["-----BEGIN PGP SIGNATURE-----", "-----BEGIN PGP MESSAGE-----", "-----BEGIN SSH SIGNATURE-----", "-----BEGIN SIGNED MESSAGE-----"]

// The same tag on another object, without its signature.
func retargetedTag(_ content: [UInt8], object: String) -> [UInt8] {
  guard let end = content.firstIndex(of: 10) else { return content }
  var out = Array("object \(object)".utf8) + content[end...]
  var at = 0
  var cut: Int?
  while at < out.count {
    if signatureStarts.contains(where: { out[at...].starts(with: $0.utf8) }) { cut = at }
    at = (out[at...].firstIndex(of: 10) ?? out.count) + 1
  }
  if let cut { out.removeSubrange(cut...) }
  return out
}

struct NewObject: Sendable {
  let type: String
  let id: String
  let content: [UInt8]
}

// The objects as one pack, which git takes in far quicker than as many single files.
func packed(_ objects: [NewObject], hash: ObjectHash) throws -> Data {
  let kinds: [String: UInt8] = ["commit": 1, "tree": 2, "tag": 4]
  var pack: [UInt8] = Array("PACK".utf8) + [0, 0, 0, 2]
  for shift in [24, 16, 8, 0] { pack.append(UInt8(truncatingIfNeeded: objects.count >> shift)) }
  var buffer: [UInt8] = []
  for object in objects {
    var size = object.content.count
    var byte = (kinds[object.type] ?? 0) << 4 | UInt8(size & 15)
    size >>= 4
    while size > 0 {
      pack.append(byte | 0x80)
      byte = UInt8(size & 0x7f)
      size >>= 7
    }
    pack.append(byte)
    var length = compressBound(uLong(object.content.count))
    if buffer.count < Int(length) { buffer = [UInt8](repeating: 0, count: Int(length)) }
    guard compress2(&buffer, &length, object.content, uLong(object.content.count), Z_DEFAULT_COMPRESSION) == Z_OK else {
      throw ActionRefused(message: String(localized: "The new history could not be packed, so nothing was changed.", bundle: .module))
    }
    pack += buffer[..<Int(length)]
  }
  switch hash {
  case .sha1: pack += Array(Insecure.SHA1.hash(data: pack))
  case .sha256: pack += Array(SHA256.hash(data: pack))
  }
  return Data(pack)
}

import Foundation

public let maxDiffLines = 5000

// One file's `git diff` or `git show` output as hunks. Combined diffs (`@@@`, a conflicted file) have no hunks here.
public func parseDiff(_ text: String, path: String, oldPath: String? = nil, limit: Int = maxDiffLines) -> FileDiff {
  var diff = FileDiff(path: path, oldPath: oldPath)
  var lines = text.split(separator: "\n", omittingEmptySubsequences: false)
  if text.hasSuffix("\n") { lines.removeLast() }

  var hunk: DiffHunk?
  var old = 0
  var new = 0
  var shown = 0
  var renamed = false
  var modeOnly = false

  func close() {
    if let hunk { diff.hunks.append(hunk) }
    hunk = nil
  }

  for line in lines {
    if line.hasPrefix("diff --git") {
      close()
      continue
    }
    if line.hasPrefix("@@ ") {
      close()
      if let start = hunkStart(line) {
        (old, new) = (start.old, start.new)
        hunk = DiffHunk(header: start.header, section: start.section, lines: [])
      }
      continue
    }
    guard hunk != nil else {
      if line.hasPrefix("Binary files ") || line.hasPrefix("GIT binary patch") { diff.binary = true }
      if line.hasPrefix("rename from ") { renamed = true }
      if line.hasPrefix("old mode ") { modeOnly = true }
      continue
    }
    shown += 1
    if shown > limit {
      diff.truncated = true
      break
    }
    let text = String(line.dropFirst())
    switch line.first {
    case "+":
      hunk?.lines.append(DiffLine(kind: .added, oldNumber: nil, newNumber: new, text: text))
      new += 1
      diff.additions += 1
    case "-":
      hunk?.lines.append(DiffLine(kind: .removed, oldNumber: old, newNumber: nil, text: text))
      old += 1
      diff.deletions += 1
    case "\\":
      hunk?.lines.append(DiffLine(kind: .note, oldNumber: nil, newNumber: nil, text: String(line.dropFirst(2))))
    default:
      // A context line, or a blank one whose single space an editor stripped.
      hunk?.lines.append(DiffLine(kind: .context, oldNumber: old, newNumber: new, text: text))
      old += 1
      new += 1
    }
  }
  close()

  if diff.binary { diff.note = String(localized: "Binary file, not shown", bundle: .module) }
  else if diff.hunks.isEmpty { diff.note = renamed ? String(localized: "Renamed, the content is the same", bundle: .module) : (modeOnly ? String(localized: "Only the file mode changed", bundle: .module) : String(localized: "No differences", bundle: .module)) }
  return diff
}

private func hunkStart(_ line: Substring) -> (old: Int, new: Int, header: String, section: String)? {
  let rest = line.dropFirst(3)
  guard let end = rest.range(of: " @@") else { return nil }
  let ranges = rest[..<end.lowerBound].split(separator: " ")
  guard ranges.count == 2, ranges[0].hasPrefix("-"), ranges[1].hasPrefix("+") else { return nil }
  func first(_ range: Substring) -> Int? { Int(range.dropFirst().split(separator: ",").first ?? "") }
  guard let old = first(ranges[0]), let new = first(ranges[1]) else { return nil }
  return (old, new, "@@ " + rest[..<end.upperBound], rest[end.upperBound...].trimmingCharacters(in: .whitespaces))
}

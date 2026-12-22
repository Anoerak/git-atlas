public struct SplitRow: Equatable, Sendable {
  public var left: DiffLine?
  public var right: DiffLine?
}

// A hunk as two columns: a context line on both sides, and a run of removed lines beside the run of added lines that follows it, line
// for line, with the shorter side left empty. A "no newline" note stays on the side of the line it follows.
public func splitRows(_ hunk: DiffHunk) -> [SplitRow] {
  var rows: [SplitRow] = []
  var removed: [DiffLine] = []
  var added: [DiffLine] = []

  func flush() {
    for index in 0..<max(removed.count, added.count) {
      rows.append(SplitRow(left: index < removed.count ? removed[index] : nil, right: index < added.count ? added[index] : nil))
    }
    removed = []
    added = []
  }

  for line in hunk.lines {
    switch line.kind {
    case .removed:
      if !added.isEmpty { flush() }
      removed.append(line)
    case .added:
      added.append(line)
    case .note:
      if !added.isEmpty { added.append(line) } else if !removed.isEmpty { removed.append(line) } else { rows.append(SplitRow(left: line, right: line)) }
    case .context, .conflict:
      flush()
      rows.append(SplitRow(left: line, right: line))
    }
  }
  flush()
  return rows
}

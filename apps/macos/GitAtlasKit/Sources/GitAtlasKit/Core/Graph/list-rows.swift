import Foundation

public struct ViewOptions: Equatable, Sendable {
  public var collapseRuns = false
  public var runLength = 3
  public var separators = false
  public init(collapseRuns: Bool = false, runLength: Int = 2, separators: Bool = false) {
    self.collapseRuns = collapseRuns
    self.runLength = runLength
    self.separators = separators
  }
}

public struct ListContext: Sendable {
  public var now: Date
  public var selected: String?
  public var headHash: String?
  public var pinned: Set<String>
  // Runs the user opened, by the hash of their first commit.
  public var expanded: Set<String>
  public init(now: Date, selected: String? = nil, headHash: String? = nil, pinned: Set<String> = [], expanded: Set<String> = []) {
    self.now = now
    self.selected = selected
    self.headHash = headHash
    self.pinned = pinned
    self.expanded = expanded
  }
}

// What the graph list draws: the commits, runs of plain commits folded into one line, and date headings.
public enum ListRow: Equatable, Identifiable, Sendable {
  case commit(GraphRow)
  case run(id: String, rows: [GraphRow])
  case sep(label: String, count: Int, segments: [LaneSegment])

  public var id: String {
    switch self {
    case .commit(let row): row.hash
    case .run(let id, _): "run:" + id
    case .sep(let label, _, _): "sep:" + label
    }
  }
}

private enum Item {
  case commit(GraphRow)
  case run(id: String, rows: [GraphRow])

  var rows: [GraphRow] {
    switch self {
    case .commit(let row): [row]
    case .run(_, let rows): rows
    }
  }

  var listRow: ListRow {
    switch self {
    case .commit(let row): .commit(row)
    case .run(let id, let rows): .run(id: id, rows: rows)
    }
  }
}

// A commit with one parent, no label and a lane that only goes straight through it, which nobody picked out.
private func isPlain(_ row: GraphRow, _ context: ListContext) -> Bool {
  if row.wip != nil || row.parents.count != 1 || row.lane.merge || !row.badges.isEmpty { return false }
  if row.hash == context.selected || row.hash == context.headHash || context.pinned.contains(row.hash) { return false }
  let column = row.lane.column
  let own = row.lane.segments.filter { $0.kind != .through }
  return own.count == 2 && own.allSatisfy { $0.from == column && $0.to == column }
}

private func rank(_ row: GraphRow, _ context: ListContext, _ view: ViewOptions) -> Int { view.separators ? bucketOf(row.authorTime, now: context.now).rank : 0 }

private func foldRuns(_ rows: [GraphRow], _ view: ViewOptions, _ context: ListContext) -> [Item] {
  var items: [Item] = []
  var index = 0
  while index < rows.count {
    let first = rows[index]
    var end = index
    if isPlain(first, context) {
      while end + 1 < rows.count {
        let next = rows[end + 1]
        let same = isPlain(next, context) && rows[end].parents[0] == next.hash && next.lane.column == first.lane.column
        if !same || rank(next, context, view) != rank(first, context, view) { break }
        end += 1
      }
    }
    if end - index + 1 >= view.runLength {
      let run = Array(rows[index...end])
      // A run the user opened stays open as separate commits.
      if context.expanded.contains(first.hash) { items.append(contentsOf: run.map { Item.commit($0) }) } else { items.append(.run(id: first.hash, rows: run)) }
      index = end + 1
    } else {
      items.append(.commit(first))
      index += 1
    }
  }
  return items
}

private func lanesBelow(_ lane: RowLane) -> [LaneSegment] {
  lane.segments.filter { $0.kind != .into }.map { LaneSegment(kind: .through, from: $0.to, to: $0.to, color: $0.color, dashed: $0.dashed, via: $0.via) }
}

private func withHeadings(_ items: [Item], _ context: ListContext) -> [ListRow] {
  var list: [ListRow] = []
  var current = -1
  var heading: (index: Int, label: String, count: Int, segments: [LaneSegment])?
  var previous: GraphRow?
  func flush() {
    if let heading { list[heading.index] = .sep(label: heading.label, count: heading.count, segments: heading.segments) }
  }
  for item in items {
    let first = item.rows[0]
    let bucket = bucketOf(first.wip != nil ? Int(context.now.timeIntervalSince1970) : first.authorTime, now: context.now)
    if bucket.rank > current {
      flush()
      current = bucket.rank
      heading = (list.count, bucket.label, 0, previous.map { lanesBelow($0.lane) } ?? [])
      list.append(.sep(label: bucket.label, count: 0, segments: []))
    }
    heading?.count += item.rows.filter { $0.wip == nil }.count
    list.append(item.listRow)
    previous = item.rows.last
  }
  flush()
  return list
}

public func buildListRows(_ rows: [GraphRow], view: ViewOptions, context: ListContext) -> [ListRow] {
  let items: [Item] = view.collapseRuns ? foldRuns(rows, view, context) : rows.map { .commit($0) }
  return view.separators ? withHeadings(items, context) : items.map(\.listRow)
}

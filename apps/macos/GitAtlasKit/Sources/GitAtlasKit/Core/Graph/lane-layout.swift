let wipColor = -1
let paletteSize = 6
let laneKeyLength = 10

// What a lane segment remembers of the commit it heads for; short, so the graph payload stays small.
func laneKey(_ hash: String) -> String { String(hash.prefix(laneKeyLength)) }

struct LayoutEntry: Sendable {
  var hash: String
  var parents: [String]
  var wip: Bool
}

struct Layout: Sendable {
  var rows: [RowLane]
  var laneCount: Int
}

private struct Lane {
  var hash: String
  var color: Int
  var dashed: Bool
}

// Entries arrive newest first and every parent comes after its children, which git log guarantees.
func layoutGraph(_ entries: [LayoutEntry], paletteSize palette: Int = paletteSize) -> Layout {
  var lanes: [Lane?] = []
  var nextColor = 0
  var laneCount = 0
  func takeColor() -> Int {
    defer { nextColor += 1 }
    return nextColor % palette
  }
  func freeSlot() -> Int { lanes.firstIndex(where: { $0 == nil }) ?? lanes.count }
  func put(_ lane: Lane?, at index: Int) {
    if index == lanes.count { lanes.append(lane) } else { lanes[index] = lane }
  }

  let rows = entries.map { entry -> RowLane in
    let before = lanes
    let incoming = before.indices.filter { before[$0]?.hash == entry.hash }
    let column = incoming.first ?? freeSlot()
    if incoming.isEmpty { put(Lane(hash: entry.hash, color: entry.wip ? wipColor : takeColor(), dashed: entry.wip), at: column) }
    let node = lanes[column]!
    var segments: [LaneSegment] = []

    for (index, lane) in before.enumerated() {
      guard let lane else { continue }
      let kind: SegmentKind = incoming.contains(index) ? .into : .through
      segments.append(LaneSegment(kind: kind, from: index, to: kind == .into ? column : index, color: lane.color, dashed: lane.dashed, via: laneKey(lane.hash)))
    }

    for index in incoming where index != column { lanes[index] = nil }
    if let first = entry.parents.first {
      let color = node.dashed ? takeColor() : node.color
      lanes[column] = Lane(hash: first, color: color, dashed: false)
      segments.append(LaneSegment(kind: .out, from: column, to: column, color: node.dashed ? wipColor : color, dashed: node.dashed, via: laneKey(first)))
      for parent in entry.parents.dropFirst() {
        var target = lanes.firstIndex(where: { $0?.hash == parent }) ?? -1
        if target < 0 {
          target = freeSlot()
          put(Lane(hash: parent, color: takeColor(), dashed: false), at: target)
        }
        segments.append(LaneSegment(kind: .out, from: column, to: target, color: lanes[target]!.color, dashed: false, via: laneKey(parent)))
      }
    } else {
      lanes[column] = nil
    }
    laneCount = max(laneCount, lanes.count, column + 1)
    return RowLane(column: column, color: node.color, merge: entry.parents.count > 1, segments: segments)
  }
  return Layout(rows: rows, laneCount: laneCount)
}

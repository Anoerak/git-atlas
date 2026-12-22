import SwiftUI

// Where the lanes of one graph row go. Ported from the extension's core/graph/geometry.ts: same numbers, so a row
// looks the same in the window, the notch and the widgets.
public struct LaneGeometry: Equatable, Sendable {
  public var rowHeight: CGFloat
  public var laneWidth: CGFloat
  public var padding: CGFloat

  public init(rowHeight: CGFloat = 28, laneWidth: CGFloat = 14, padding: CGFloat = 6) {
    self.rowHeight = rowHeight
    self.laneWidth = laneWidth
    self.padding = padding
  }

  public func laneX(_ lane: Int) -> CGFloat { padding + CGFloat(lane) * laneWidth + laneWidth / 2 }
  public func width(laneCount: Int) -> CGFloat { padding * 2 + CGFloat(max(laneCount, 1)) * laneWidth }
}

public struct LanePath {
  public var path: Path
  public var color: Int
  public var dashed: Bool
  // The lane leads to a commit of the branch kept in focus.
  public var lit = false
}

private func segmentPath(_ g: LaneGeometry, _ segment: LaneSegment, column: Int) -> Path {
  let height = g.rowHeight
  let mid = height / 2
  let from = g.laneX(segment.from)
  let to = g.laneX(segment.to)
  var path = Path()
  switch segment.kind {
  case .through:
    path.move(to: CGPoint(x: from, y: 0))
    path.addLine(to: CGPoint(x: from, y: height))
  case .into:
    path.move(to: CGPoint(x: from, y: 0))
    if from == to {
      path.addLine(to: CGPoint(x: from, y: mid))
    } else {
      let node = g.laneX(column)
      path.addCurve(to: CGPoint(x: node, y: mid), control1: CGPoint(x: from, y: mid), control2: CGPoint(x: node, y: 0))
    }
  case .out:
    path.move(to: CGPoint(x: from, y: mid))
    if from == to {
      path.addLine(to: CGPoint(x: from, y: height))
    } else {
      path.addCurve(to: CGPoint(x: to, y: height), control1: CGPoint(x: from, y: height), control2: CGPoint(x: to, y: mid))
    }
  }
  return path
}

// Segments of one colour and style are joined into one path, so a row draws in a few strokes.
public func rowPaths(_ g: LaneGeometry, _ lane: RowLane, focus: Set<String>? = nil) -> [LanePath] {
  var order: [String] = []
  var groups: [String: LanePath] = [:]
  for segment in lane.segments {
    let lit = focus?.contains(segment.via) ?? false
    let key = "\(segment.color):\(segment.dashed):\(lit)"
    let path = segmentPath(g, segment, column: lane.column)
    if var group = groups[key] {
      group.path.addPath(path)
      groups[key] = group
    } else {
      order.append(key)
      groups[key] = LanePath(path: path, color: segment.color, dashed: segment.dashed, lit: lit)
    }
  }
  return order.compactMap { groups[$0] }
}

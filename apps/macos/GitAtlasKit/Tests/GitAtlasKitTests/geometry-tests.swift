import SwiftUI
import Testing
@testable import GitAtlasKit

struct GeometryTests {
  @Test func laneAndWidthNumbersMatchTheExtension() {
    let g = LaneGeometry(rowHeight: 44, laneWidth: 14, padding: 8)
    #expect(g.laneX(0) == 15)
    #expect(g.width(laneCount: 2) == CGFloat(16 + 28))
    #expect(g.width(laneCount: 0) == CGFloat(16 + 14))
  }

  @Test func segmentsOfOneColourAreJoinedAndDashedOnesStayApart() {
    let g = LaneGeometry(rowHeight: 44, laneWidth: 14, padding: 8)
    let entries = [LayoutEntry(hash: "m", parents: ["a", "b"], wip: false), LayoutEntry(hash: "a", parents: ["base"], wip: false), LayoutEntry(hash: "b", parents: ["base"], wip: false), LayoutEntry(hash: "base", parents: [], wip: false)]
    let layout = layoutGraph(entries)
    let paths = rowPaths(g, layout.rows[1])
    #expect(Set(paths.map { "\($0.color):\($0.dashed)" }).count == paths.count)
    #expect(!rowPaths(g, layout.rows[0]).isEmpty)
    let wip = layoutGraph([LayoutEntry(hash: "w", parents: ["h"], wip: true), LayoutEntry(hash: "h", parents: [], wip: false)])
    #expect(rowPaths(g, wip.rows[0]).contains { $0.dashed })
  }
}

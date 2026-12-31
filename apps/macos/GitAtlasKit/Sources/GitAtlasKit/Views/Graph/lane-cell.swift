import SwiftUI

public enum LanePalette {
  // The dark theme's six lane colours, from the approved mock-up, and the same six deepened to read on a light background.
  static let darkHex: [UInt32] = [0x4da3ff, 0xc586c0, 0x4ec9b0, 0xe2a53a, 0xf2777a, 0x9ccc65]
  static let lightHex: [UInt32] = [0x0969da, 0x8250df, 0x0e8a77, 0xbc7a00, 0xcf222e, 0x4f9a1d]
  public static let dark: [Color] = darkHex.map { Color(hex: $0) }
  public static let adaptive: [Color] = zip(lightHex, darkHex).enumerated().map {
    Color.look(.lane($0.offset), else: Color(light: Color(hex: $0.element.0), dark: Color(hex: $0.element.1)))
  }
  static let uncommitted = Color(light: .black.opacity(0.3), dark: .white.opacity(0.35))
  static let uncommittedNode = Color(light: .black.opacity(0.45), dark: .white.opacity(0.5))

  static func color(_ index: Int, in palette: [Color]) -> Color {
    index < 0 ? uncommitted : palette[index % palette.count]
  }
}

// The lanes and the node of one graph row.
public struct LaneCell: View {
  let row: GraphRow
  let geometry: LaneGeometry
  let laneCount: Int
  let palette: [Color]
  // False for the lanes only, as on a folded run or a heading.
  let node: Bool
  // The lane keys of the branch kept in focus (the lanes leading elsewhere fade), and whether this row's own node fades.
  let focus: Set<String>?
  let fadeNode: Bool

  public init(row: GraphRow, geometry: LaneGeometry, laneCount: Int, palette: [Color] = LanePalette.adaptive, node: Bool = true,
              focus: Set<String>? = nil, fadeNode: Bool = false) {
    self.node = node
    self.focus = focus
    self.fadeNode = fadeNode
    self.row = row
    self.geometry = geometry
    self.laneCount = laneCount
    self.palette = palette
  }

  public var body: some View {
    Canvas { context, _ in
      for lane in rowPaths(geometry, row.lane, focus: focus) {
        let style = StrokeStyle(lineWidth: 2, lineCap: .round, dash: lane.dashed ? [3, 3] : [])
        let color = lane.color < 0 ? LanePalette.uncommitted : LanePalette.color(lane.color, in: palette)
        context.stroke(lane.path, with: .color(focus != nil && !lane.lit ? color.opacity(0.22) : color), style: style)
      }
      if node {
        var nodeContext = context
        if fadeNode { nodeContext.opacity = 0.32 }
        drawNode(nodeContext)
      }
    }
    .frame(width: geometry.width(laneCount: laneCount), height: geometry.rowHeight)
    .accessibilityHidden(true)
  }

  private func drawNode(_ context: GraphicsContext) {
    let center = CGPoint(x: geometry.laneX(row.lane.column), y: geometry.rowHeight / 2)
    func circle(_ radius: CGFloat) -> Path { Path(ellipseIn: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2)) }
    if row.wip != nil {
      context.fill(circle(4.2), with: .color(.look(.background, else: .black)))
      context.stroke(circle(4.2), with: .color(LanePalette.uncommittedNode), style: StrokeStyle(lineWidth: 2, dash: [2.4, 2]))
    } else if row.lane.merge {
      context.fill(circle(4.6), with: .color(.look(.background, else: .black)))
      context.stroke(circle(4.6), with: .color(LanePalette.color(row.lane.color, in: palette)), lineWidth: 2.2)
    } else {
      context.fill(circle(4.2), with: .color(LanePalette.color(row.lane.color, in: palette)))
    }
  }
}

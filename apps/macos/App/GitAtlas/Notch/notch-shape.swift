import GitAtlasKit
import SwiftUI

// The outline from the approved boards: flat on top with a small outward curve (the ear) where it meets the menu bar,
// then straight sides and rounded bottom corners. `ear` is also the inset of the content on both sides.
extension NotchGeometry {
  // The camera housing hides exactly the notch's width. A header row leaves that much room, and a margin each side so text keeps clear
  // of the housing's rounded edges.
  static let headerMargin: CGFloat = 12
  var headerGap: CGFloat { width + 2 * Self.headerMargin }
}

nonisolated struct NotchShape: Shape {
  // The inset of the content from the window edge once the panel is open.
  static let openEar: CGFloat = 9

  var ear: CGFloat
  var radius: CGFloat

  var animatableData: AnimatablePair<CGFloat, CGFloat> {
    get { AnimatablePair(ear, radius) }
    set { ear = newValue.first; radius = newValue.second }
  }

  func path(in rect: CGRect) -> Path {
    let w = rect.width, h = rect.height
    let e = min(ear, w / 2), r = min(radius, max(0, h - e), max(0, w / 2 - e))
    var path = Path()
    path.move(to: CGPoint(x: 0, y: 0))
    path.addLine(to: CGPoint(x: w, y: 0))
    path.addCurve(to: CGPoint(x: w - e, y: e), control1: CGPoint(x: w - e * 0.55, y: 0), control2: CGPoint(x: w - e, y: e * 0.45))
    path.addLine(to: CGPoint(x: w - e, y: h - r))
    path.addCurve(to: CGPoint(x: w - e - r, y: h), control1: CGPoint(x: w - e, y: h - r * 0.45), control2: CGPoint(x: w - e - r * 0.55, y: h))
    path.addLine(to: CGPoint(x: e + r, y: h))
    path.addCurve(to: CGPoint(x: e, y: h - r), control1: CGPoint(x: e + r * 0.55, y: h), control2: CGPoint(x: e, y: h - r * 0.45))
    path.addLine(to: CGPoint(x: e, y: e))
    path.addCurve(to: CGPoint(x: 0, y: 0), control1: CGPoint(x: e, y: e * 0.45), control2: CGPoint(x: e * 0.55, y: 0))
    path.closeSubpath()
    return path.offsetBy(dx: rect.minX, dy: rect.minY)
  }
}

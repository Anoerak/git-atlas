import AppKit

// The app's mark in other colours than the icon it ships with, drawn on the grid of the extension's artwork (tools/make-icon.py).
public enum AppIconStyle: String, CaseIterable, Identifiable, Sendable {
  case standard = "default", mono
  case catppuccinMocha = "catppuccin-mocha", catppuccinLatte = "catppuccin-latte", nord, dracula, gruvbox

  public var id: String { rawValue }

  struct Colours {
    let top, bottom, trunk, branch: UInt32
  }

  // None for the default: the app keeps the icon it ships with.
  var colours: Colours? {
    switch self {
    case .standard: nil
    case .mono: Colours(top: 0x3b3e44, bottom: 0x1d1f23, trunk: 0xf2f3f5, branch: 0x9aa0a9)
    case .catppuccinMocha: Colours(top: 0x2b2b40, bottom: 0x181825, trunk: 0x89b4fa, branch: 0x94e2d5)
    case .catppuccinLatte: Colours(top: 0xffffff, bottom: 0xdce0e8, trunk: 0x1e66f5, branch: 0x179299)
    case .nord: Colours(top: 0x434c5e, bottom: 0x2e3440, trunk: 0x88c0d0, branch: 0xa3be8c)
    case .dracula: Colours(top: 0x3b3d4f, bottom: 0x21222c, trunk: 0xbd93f9, branch: 0xff79c6)
    case .gruvbox: Colours(top: 0x3c3836, bottom: 0x1d2021, trunk: 0xfe8019, branch: 0xb8bb26)
    }
  }

  // Drawn into a bitmap of its own, so that it comes out the same wherever it is shown.
  public func image() -> NSImage? {
    let side = 1024
    guard let colours, let space = CGColorSpace(name: CGColorSpace.sRGB),
          let context = CGContext(data: nil, width: side, height: side, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
    Self.draw(colours, in: context, side: CGFloat(side))
    return context.makeImage().map { NSImage(cgImage: $0, size: NSSize(width: side, height: side)) }
  }

  // Laid out on a canvas of 1024 with y downwards, as the artwork is: the system's rounded tile of 824, its shadow, and the two lines with their commits.
  private static func draw(_ colours: Colours, in context: CGContext, side: CGFloat) {
    func colour(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
      CGColor(srgbRed: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255, blue: CGFloat(hex & 0xff) / 255, alpha: alpha)
    }
    func tile(inset: CGFloat) -> CGPath {
      let box = CGRect(x: 100, y: 100, width: 824, height: 824).insetBy(dx: inset, dy: inset)
      return CGPath(roundedRect: box, cornerWidth: 184 - inset, cornerHeight: 184 - inset, transform: nil)
    }
    context.saveGState()
    context.translateBy(x: 0, y: side)
    context.scaleBy(x: side / 1024, y: -side / 1024)

    // A shadow's offset is not turned over with the canvas: it is scaled here and points down the screen.
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: -12 * side / 1024), blur: 28 * side / 1024, color: colour(0x000000, 0.38))
    context.addPath(tile(inset: 0))
    context.setFillColor(colour(colours.bottom))
    context.fillPath()
    context.restoreGState()

    context.saveGState()
    context.addPath(tile(inset: 0))
    context.clip()
    if let gradient = CGGradient(colorsSpace: nil, colors: [colour(colours.top), colour(colours.bottom)] as CFArray, locations: [0, 1]) {
      context.drawLinearGradient(gradient, start: CGPoint(x: 512, y: 100), end: CGPoint(x: 512, y: 924), options: [])
    }
    context.restoreGState()

    let light = colours.top == 0xffffff
    context.addPath(tile(inset: 2))
    context.setStrokeColor(colour(light ? 0x000000 : 0xffffff, 0.09))
    context.setLineWidth(4)
    context.strokePath()

    // The mark is drawn on a grid of 256, centred on the tile.
    context.translateBy(x: 512, y: 512)
    context.scaleBy(x: 3.6 * 824 / 1024, y: 3.6 * 824 / 1024)
    context.translateBy(x: -128, y: -128)
    let ring = LookPalette.mix(colours.top, colours.bottom, 50)
    func line(_ path: CGPath, _ hex: UInt32) {
      context.addPath(path)
      context.setStrokeColor(colour(hex))
      context.setLineWidth(12)
      context.setLineCap(.round)
      context.setLineJoin(.round)
      context.strokePath()
    }
    func commit(_ x: CGFloat, _ y: CGFloat, _ radius: CGFloat, _ hex: UInt32) {
      let box = CGRect(x: x - radius, y: y - radius, width: radius * 2, height: radius * 2)
      context.setFillColor(colour(hex))
      context.fillEllipse(in: box)
      context.setStrokeColor(colour(ring))
      context.setLineWidth(7)
      context.strokeEllipse(in: box)
    }
    let branch = CGMutablePath()
    branch.move(to: CGPoint(x: 88, y: 52))
    branch.addCurve(to: CGPoint(x: 170, y: 96), control1: CGPoint(x: 88, y: 78), control2: CGPoint(x: 170, y: 66))
    branch.addLine(to: CGPoint(x: 170, y: 160))
    branch.addCurve(to: CGPoint(x: 88, y: 204), control1: CGPoint(x: 170, y: 190), control2: CGPoint(x: 88, y: 178))
    line(branch, colours.branch)
    for y in [96, 160] as [CGFloat] { commit(170, y, 15, colours.branch) }
    let trunk = CGMutablePath()
    trunk.move(to: CGPoint(x: 88, y: 52))
    trunk.addLine(to: CGPoint(x: 88, y: 204))
    line(trunk, colours.trunk)
    for y in [52, 128, 204] as [CGFloat] { commit(88, y, 17, colours.trunk) }
    context.restoreGState()
  }
}

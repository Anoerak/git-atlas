import AppKit
import GitAtlasKit
import SwiftUI

// The colours of added and removed lines. Each appearance has its own pair, chosen in Settings. A line is that colour at a strength that
// reads on the appearance, and its number column is stronger, as on GitHub.
struct DiffColors: Equatable {
  static let addedLight = 0x2da44e
  static let removedLight = 0xd1242f
  static let addedDark = 0x3fb950
  static let removedDark = 0xf85149

  var added: Color
  var removed: Color
  var addedLine: Color
  var addedNumber: Color
  var removedLine: Color
  var removedNumber: Color

  init(added: Int, removed: Int, dark: Bool) {
    let line = dark ? 0.2 : 0.22
    let number = dark ? 0.4 : 0.42
    self.added = Color(hex: UInt32(added))
    self.removed = Color(hex: UInt32(removed))
    addedLine = Color(hex: UInt32(added), opacity: line)
    addedNumber = Color(hex: UInt32(added), opacity: number)
    removedLine = Color(hex: UInt32(removed), opacity: line)
    removedNumber = Color(hex: UInt32(removed), opacity: number)
  }
}

extension EnvironmentValues {
  @Entry var diffColors = DiffColors(added: DiffColors.addedLight, removed: DiffColors.removedLight, dark: false)
}

extension Color {
  // The colour as six hex digits in sRGB, for storing what a colour picker returns.
  var hexValue: Int {
    let c = NSColor(self).usingColorSpace(.sRGB) ?? .gray
    return Int((c.redComponent * 255).rounded()) << 16 | Int((c.greenComponent * 255).rounded()) << 8 | Int((c.blueComponent * 255).rounded())
  }
}

// Puts the colours chosen for the current appearance into the environment of the diff under it.
struct DiffColorsProvider: ViewModifier {
  @Environment(\.colorScheme) private var scheme
  @Environment(\.look) private var look
  @AppStorage(StoreKey.diffAddedLight, store: AppDefaults.store) private var addedLight = DiffColors.addedLight
  @AppStorage(StoreKey.diffRemovedLight, store: AppDefaults.store) private var removedLight = DiffColors.removedLight
  @AppStorage(StoreKey.diffAddedDark, store: AppDefaults.store) private var addedDark = DiffColors.addedDark
  @AppStorage(StoreKey.diffRemovedDark, store: AppDefaults.store) private var removedDark = DiffColors.removedDark

  func body(content: Content) -> some View {
    let dark = scheme == .dark
    var added = dark ? addedDark : addedLight
    var removed = dark ? removedDark : removedLight
    if let palette = look.palette {
      if added == (dark ? DiffColors.addedDark : DiffColors.addedLight) { added = Int(palette.hex(.passing)) }
      if removed == (dark ? DiffColors.removedDark : DiffColors.removedLight) { removed = Int(palette.hex(.failing)) }
    }
    return content.environment(\.diffColors, DiffColors(added: added, removed: removed, dark: dark))
  }
}

import AppKit
import SwiftUI

public extension Color {
  // 0xRRGGBB with an opacity.
  init(hex: UInt32, opacity: Double = 1) {
    self.init(.sRGB, red: Double((hex >> 16) & 0xff) / 255, green: Double((hex >> 8) & 0xff) / 255, blue: Double(hex & 0xff) / 255, opacity: opacity)
  }

  // Follows the appearance of the window it is drawn in.
  init(light: Color, dark: Color) {
    self.init(nsColor: NSColor(name: nil) { appearance in
      appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? NSColor(dark) : NSColor(light)
    })
  }
}

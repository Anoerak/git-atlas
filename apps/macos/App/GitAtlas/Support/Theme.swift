import GitAtlasKit
import SwiftUI

// Git Atlas' content colours, as in the approved mock-up. Bars, panes and buttons are system Liquid Glass and carry none.
enum Theme {
  // Text and fills come as a light and a dark value; the dark ones are the approved mock-up's.
  static let text = Color(light: Color(hex: 0x24292f), dark: Color(hex: 0xcccccc))
  static let dim = Color(light: Color(hex: 0x57606a), dark: Color(hex: 0x9d9d9d))
  static let muted = Color(hex: 0x6e7681)
  static let faint = ink(0.4)
  static let secondary = ink(0.62)
  static let accent = Color(hex: 0x0a84ff)
  static let chip = Color(light: .black.opacity(0.07), dark: .white.opacity(0.12))
  static let chipSoft = Color(light: .black.opacity(0.05), dark: .white.opacity(0.08))
  static let hover = Color(light: .black.opacity(0.04), dark: .white.opacity(0.05))
  // The commit message box, set into the glass.
  static let field = Color(light: .black.opacity(0.05), dark: .black.opacity(0.28))
  static let strong = Color(light: Color(hex: 0x1f2328), dark: .white)
  static let rowSelected = Color(hex: 0x0a84ff, opacity: 0.28)
  static let passing = Color(light: Color(hex: 0x1a7f37), dark: Color(hex: 0x81b88b))
  static let failing = Color(light: Color(hex: 0xcf222e), dark: Color(hex: 0xf2777a))
  static let running = Color(light: Color(hex: 0x9a6700), dark: Color(hex: 0xe2a53a))
  static let added = passing
  static let removed = Color(light: Color(hex: 0xcf222e), dark: Color(hex: 0xe2736b))
  static let tag = Color(light: Color(hex: 0x8a6100), dark: Color(hex: 0xe2c08d))
  static let merged = Color(light: Color(hex: 0x8250df), dark: Color(hex: 0xa371f7))
  static let moved = Color(light: Color(hex: 0x0969da), dark: Color(hex: 0x7cb4ff))

  // White at an opacity on the dark window, black on the light one.
  static func ink(_ opacity: Double) -> Color { Color(light: .black.opacity(opacity), dark: .white.opacity(opacity)) }

  static let base: Font = .system(size: 12.5)
  static let small: Font = .system(size: 11.5)
  static let mono: Font = .system(size: 11.5, design: .monospaced)
}

extension ChangeStatus {
  // Letter chip colours: modified gold, added and untracked green, deleted red, moved and copied blue, conflicts red.
  var tint: Color {
    switch self {
    case .M, .T: Theme.tag
    case .A, .U: Theme.added
    case .D, .X: Theme.removed
    case .R, .C: Theme.moved
    }
  }
}

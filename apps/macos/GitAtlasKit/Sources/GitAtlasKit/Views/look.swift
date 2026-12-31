import SwiftUI

// A look is a palette of colours for a whole window. The default one has none: the window takes the system's colours and glass.
public enum Look: String, CaseIterable, Identifiable, Sendable {
  case standard = "default"
  case catppuccinMocha = "catppuccin-mocha"
  case catppuccinLatte = "catppuccin-latte"
  case nord
  case dracula
  case gruvbox

  public var id: String { rawValue }

  // As each palette's project publishes them; the Linux app's files hold the same values.
  public var palette: LookPalette? {
    switch self {
    case .standard: nil
    case .catppuccinMocha:
      LookPalette(dark: true, background: 0x1e1e2e, surface: 0x181825, foreground: 0xcdd6f4, accent: 0x89b4fa, blue: 0x89b4fa,
                  green: 0xa6e3a1, red: 0xf38ba8, yellow: 0xf9e2af, magenta: 0xcba6f7, cyan: 0x94e2d5)
    case .catppuccinLatte:
      LookPalette(dark: false, background: 0xeff1f5, surface: 0xe6e9ef, foreground: 0x4c4f69, accent: 0x1e66f5, blue: 0x1e66f5,
                  green: 0x40a02b, red: 0xd20f39, yellow: 0xdf8e1d, magenta: 0x8839ef, cyan: 0x179299)
    case .nord:
      LookPalette(dark: true, background: 0x2e3440, surface: 0x232730, foreground: 0xd8dee9, accent: 0x88c0d0, blue: 0x81a1c1,
                  green: 0xa3be8c, red: 0xbf616a, yellow: 0xebcb8b, magenta: 0xb48ead, cyan: 0x8fbcbb)
    case .dracula:
      LookPalette(dark: true, background: 0x282a36, surface: 0x21222c, foreground: 0xf8f8f2, accent: 0xbd93f9, blue: 0xbd93f9,
                  green: 0x50fa7b, red: 0xff5555, yellow: 0xf1fa8c, magenta: 0xff79c6, cyan: 0x8be9fd)
    case .gruvbox:
      LookPalette(dark: true, background: 0x282828, surface: 0x1d2021, foreground: 0xebdbb2, accent: 0xfe8019, blue: 0x83a598,
                  green: 0xb8bb26, red: 0xfb4934, yellow: 0xfabd2f, magenta: 0xd3869b, cyan: 0x8ec07c)
    }
  }
}

// What a colour is for.
public enum LookRole: Hashable, Sendable {
  case background, surface, text, strong, dim, muted, accent, passing, failing, running, moved, merged
  case lane(Int)
}

public struct LookPalette: Equatable, Sendable {
  public let dark: Bool
  let background, surface, foreground, accent, blue, green, red, yellow, magenta, cyan: UInt32

  public func hex(_ role: LookRole) -> UInt32 {
    switch role {
    case .background: background
    case .surface: surface
    case .text: foreground
    case .strong: Self.mix(foreground, extreme, 35)
    case .dim: readable(Self.mix(foreground, background, 20), 4.5)
    case .muted: readable(Self.mix(foreground, background, 35), 3.5)
    // Buttons and badges filled with the accent carry white text.
    case .accent: Self.steps.lazy.map { Self.mix(accent, 0x000000, $0) }.first { Self.contrast($0, 0xffffff) >= 3 } ?? accent
    case .passing: readable(green, 3)
    case .failing: readable(red, 3)
    case .running: readable(yellow, 3)
    case .moved: readable(blue, 3)
    case .merged: readable(magenta, 3)
    case .lane(let index): readable([blue, magenta, cyan, yellow, red, green][index % 6], 3)
    }
  }

  // White on a dark palette and black on a light one.
  private var extreme: UInt32 { dark ? 0xffffff : 0x000000 }

  // A colour too close to the background is moved away from it, keeping its hue, until it can be read.
  private func readable(_ color: UInt32, _ ratio: Double) -> UInt32 {
    Self.steps.lazy.map { Self.mix(color, extreme, $0) }.first { Self.contrast($0, background) >= ratio } ?? extreme
  }

  private static let steps = stride(from: 0, through: 100, by: 5)

  // `percent` of the other colour in the result.
  static func mix(_ color: UInt32, _ other: UInt32, _ percent: Int) -> UInt32 {
    [16, 8, 0].reduce(0) { result, shift in
      let a = Int((color >> shift) & 0xff), b = Int((other >> shift) & 0xff)
      return result | UInt32((a * (100 - percent) + b * percent + 50) / 100) << shift
    }
  }

  // The contrast ratio of the web guidelines, from 1 to 21.
  public static func contrast(_ a: UInt32, _ b: UInt32) -> Double {
    func luminance(_ color: UInt32) -> Double {
      let parts = [16, 8, 0].map { shift -> Double in
        let c = Double((color >> shift) & 0xff) / 255
        return c <= 0.04045 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4)
      }
      return 0.2126 * parts[0] + 0.7152 * parts[1] + 0.0722 * parts[2]
    }
    let (first, second) = (luminance(a), luminance(b))
    return (max(first, second) + 0.05) / (min(first, second) + 0.05)
  }
}

extension EnvironmentValues {
  @Entry public var look: Look = .standard
}

// A colour that is the look's where the view has one and the given colour elsewhere, so the notch keeps its own.
private struct LookStyle: ShapeStyle, Hashable {
  let role: LookRole
  let opacity: Double
  let fallback: Color

  func resolve(in environment: EnvironmentValues) -> Color.Resolved {
    guard let palette = environment.look.palette else { return fallback.resolve(in: environment) }
    return Color(hex: palette.hex(role)).opacity(opacity).resolve(in: environment)
  }
}

extension Color {
  public static func look(_ role: LookRole, opacity: Double = 1, else fallback: Color) -> Color {
    Color(LookStyle(role: role, opacity: opacity, fallback: fallback))
  }
}

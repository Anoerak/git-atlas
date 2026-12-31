import GitAtlasKit
import SwiftUI

extension Look {
  var label: String {
    switch self {
    case .standard: String(localized: "Default")
    case .catppuccinMocha: "Catppuccin Mocha"
    case .catppuccinLatte: "Catppuccin Latte"
    case .nord: "Nord"
    case .dracula: "Dracula"
    case .gruvbox: "Gruvbox"
    }
  }
}

// Gives a window the chosen look, and the light or dark that goes with it: a look brings its own, else the Appearance setting decides.
struct WindowLook: ViewModifier {
  @AppStorage(StoreKey.look, store: AppDefaults.store) private var stored = Look.standard.rawValue
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  func body(content: Content) -> some View {
    let look = Look(rawValue: stored) ?? .standard
    content
      .tint(look.palette == nil ? nil : Theme.accent)
      .environment(\.look, look)
      .preferredColorScheme(look.palette.map { $0.dark ? .dark : .light } ?? (Appearance(rawValue: appearance) ?? .system).scheme)
  }
}

extension View {
  // The look's own colour behind a pane and what scrolls in it; the default look leaves the system's.
  func lookBackground(_ role: LookRole = .background) -> some View { modifier(LookBackground(role: role)) }
}

private struct LookBackground: ViewModifier {
  @Environment(\.look) private var look
  let role: LookRole

  func body(content: Content) -> some View {
    content
      .scrollContentBackground(look.palette == nil ? .automatic : .hidden)
      .background { if let palette = look.palette { Color(hex: palette.hex(role)).ignoresSafeArea() } }
  }
}

// A system material, as behind a bar pinned over a list; under a look, the look's darker shade.
struct LookMaterial: ShapeStyle {
  let otherwise: Material

  func resolve(in environment: EnvironmentValues) -> AnyShapeStyle {
    environment.look.palette.map { AnyShapeStyle(Color(hex: $0.hex(.surface))) } ?? AnyShapeStyle(otherwise)
  }
}

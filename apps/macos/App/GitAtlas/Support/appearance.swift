import SwiftUI

// Follow the system by default; the View menu can pin the window to light or dark.
enum Appearance: String, CaseIterable, Identifiable {
  case system, light, dark

  var id: String { rawValue }

  var label: String {
    switch self {
    case .system: String(localized: "Match System")
    case .light: String(localized: "Light")
    case .dark: String(localized: "Dark")
    }
  }

  var scheme: ColorScheme? {
    switch self {
    case .system: nil
    case .light: .light
    case .dark: .dark
    }
  }
}

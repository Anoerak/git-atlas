import AppKit
import GitAtlasKit

extension AppIconStyle {
  var label: String {
    switch self {
    case .standard: String(localized: "Default")
    case .mono: String(localized: "Mono")
    case .catppuccinMocha: "Catppuccin Mocha"
    case .catppuccinLatte: "Catppuccin Latte"
    case .nord: "Nord"
    case .dracula: "Dracula"
    case .gruvbox: "Gruvbox"
    }
  }
}

// The icon in the Dock and the app switcher while the app runs. The system has no call to change the one in Finder, and writing it
// into the app would break its signature.
@MainActor enum AppIcon {
  static var shipped: NSImage { NSWorkspace.shared.icon(forFile: Bundle.main.bundlePath) }

  static func apply() {
    let chosen = AppDefaults.store.string(forKey: StoreKey.appIcon).flatMap(AppIconStyle.init) ?? .standard
    NSApp.applicationIconImage = chosen.image()
  }
}

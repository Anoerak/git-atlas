import CoreGraphics
import GitAtlasKit
import Observation

enum NotchTab: String, CaseIterable, Identifiable {
  case graph = "Graph"
  case changes = "Changes"
  case pulls = "Pull requests"
  case inbox = "Inbox"

  var title: String {
    switch self {
    case .graph: String(localized: "Graph")
    case .changes: String(localized: "Changes")
    case .pulls: String(localized: "Pull requests")
    case .inbox: String(localized: "Inbox")
    }
  }

  var id: String { rawValue }

  // Which view of the app this tab shows, for the rule that skips a notice about what is already in front.
  var surface: EventSurface {
    switch self {
    case .graph: .graph
    case .changes: .changes
    case .pulls: .pulls
    case .inbox: .inbox
    }
  }
}

// What is drawn, in points. `leading` and `trailing` are how far the shape reaches left and right of the notch zone; the 220 pt zone
// itself is never drawn on.
struct NotchLayout: Equatable {
  var leading: CGFloat
  var trailing: CGFloat
  var height: CGFloat
}

// The state of the notch UI. The controller moves it, the views read it.
@Observable
final class NotchModel {
  var geometry = NotchGeometry(hardware: false, width: artificialNotchWidth, height: fallbackNotchHeight)
  var isOpen = false
  // A click keeps it open: it no longer closes when the pointer leaves.
  var pinned = false
  // How far the panel itself reaches left of the notch zone. It can be larger than what is drawn while the shape animates.
  var panelLeading: CGFloat = 0
  var drawn = NotchLayout(leading: 0, trailing: 0, height: fallbackNotchHeight)
  var expanded = false
  // The activity whose card the open panel shows instead of the tabs.
  var card: String?
  // The row of the Changes tab under the keyboard's highlight, and a request for the commit box to take the keyboard.
  var changeRow: Int?
  var wantsCommitBox = false
  var tab: NotchTab {
    didSet { AppDefaults.store.set(tab.rawValue, forKey: StoreKey.notchTab) }
  }

  init() {
    tab = NotchTab(rawValue: AppDefaults.store.string(forKey: StoreKey.notchTab) ?? "") ?? .graph
  }
}

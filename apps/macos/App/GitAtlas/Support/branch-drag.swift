import GitAtlasKit
import SwiftUI

// A local branch label dragged onto a commit moves the branch there (after the dialog shows what changes). The label travels as plain
// text with a prefix, so a drop of anything else is ignored and no type has to be declared in the app's Info.plist.
enum BranchDrag {
  private static let prefix = "git-atlas-branch:"

  static func payload(_ branch: String) -> String { prefix + branch }

  static func branch(in items: [String]) -> String? {
    items.first { $0.hasPrefix(prefix) }.map { String($0.dropFirst(prefix.count)) }
  }

  static func canDrag(_ badge: RefBadge) -> Bool { badge.kind == .head || badge.kind == .local }
}

extension View {
  // Only local branch labels (and the checked-out one) can be picked up.
  @ViewBuilder func branchDraggable(_ badge: RefBadge) -> some View {
    if BranchDrag.canDrag(badge) { draggable(BranchDrag.payload(badge.label)) } else { self }
  }
}

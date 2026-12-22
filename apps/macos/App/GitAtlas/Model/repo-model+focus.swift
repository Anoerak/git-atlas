import GitAtlasKit

extension RepoModel {
  // The tip of the branch a badge names, from the loaded refs; nil for a tag or a stash.
  func tip(of badge: RefBadge) -> String? {
    switch badge.kind {
    case .head, .local: refs?.branches.first { $0.name == badge.label }?.hash
    case .remote: refs?.remotes.first { $0.name == badge.label }?.hash
    case .tag, .stash: nil
    }
  }

  func canFocus(_ badge: RefBadge) -> Bool { tip(of: badge) != nil }

  func focus(on badge: RefBadge) {
    guard let rows = graph?.rows, let tip = tip(of: badge),
          let plan = planFocus(rows: rows, refs: refs, label: badge.label, kind: badge.kind, tip: tip) else { return }
    focusBadge = badge
    focus = plan
  }

  func clearFocus() {
    focus = nil
    focusBadge = nil
  }

  // The graph or the refs were read again: the branch may have moved, or be gone.
  func refocus() {
    guard let badge = focusBadge else { return }
    guard let rows = graph?.rows, let tip = tip(of: badge),
          let plan = planFocus(rows: rows, refs: refs, label: badge.label, kind: badge.kind, tip: tip) else { return clearFocus() }
    if plan != focus { focus = plan }
  }
}

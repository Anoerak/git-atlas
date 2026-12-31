import Foundation

private func none(_ reason: String) -> (plan: UndoPlan?, reason: String?) { (nil, reason) }

// A whole sentence for each kind: the word in the middle does not fit every language.
private func keepPlan(_ kind: ReflogKind, _ hash: String) -> (title: String, detail: String) {
  let back = shortHash(hash)
  let (title, returns): (String, String) = switch kind {
  case .merge: (String(localized: "Undo merge", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the merge.", bundle: .module))
  case .pull: (String(localized: "Undo pull", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the pull.", bundle: .module))
  case .cherryPick: (String(localized: "Undo cherry-pick", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the cherry-pick.", bundle: .module))
  case .revert: (String(localized: "Undo revert", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the revert.", bundle: .module))
  case .rebase: (String(localized: "Undo rebase", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the rebase.", bundle: .module))
  default: (String(localized: "Undo reset", bundle: .module),
      String(localized: "The branch goes back to \(back), where it was before the reset.", bundle: .module))
  }
  return (title, "\(returns) \(String(localized: "Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.", bundle: .module))")
}

private func planCheckout(_ entry: ReflogEntry, before: ReflogEntry) -> (plan: UndoPlan?, reason: String?) {
  guard let move = checkoutMove(entry.subject) else { return none(String(localized: "Git Atlas cannot undo \"\(entry.subject)\".", bundle: .module)) }
  let detached = isFullHash(move.from)
  let place = detached ? shortHash(move.from) : move.from
  return (UndoPlan(mode: .checkout, title: String(localized: "Undo checkout", bundle: .module), detail: String(localized: "Switch back to \(place). Your commits do not change.", bundle: .module), hash: before.hash, ref: detached ? nil : move.from), nil)
}

// The first entry of the rebase that `entries[0]` finished, so the branch can go back to where it was before it.
private func beforeRebase(_ entries: [ReflogEntry]) -> ReflogEntry? {
  guard let start = entries.firstIndex(where: { rebaseStep($0.subject) == "start" }) else { return nil }
  return start + 1 < entries.count ? entries[start + 1] : nil
}

// Works out what undoing the newest reflog entry means, from the reflog alone.
public func planUndo(_ entries: [ReflogEntry]) -> (plan: UndoPlan?, reason: String?) {
  guard let last = entries.first else { return none(String(localized: "There is no history yet.", bundle: .module)) }
  guard entries.count > 1 else { return none(String(localized: "This is the first entry of the history, so there is nothing before it.", bundle: .module)) }
  let previous = entries[1]
  if last.kind == .checkout { return planCheckout(last, before: previous) }
  if last.kind == .other { return none(String(localized: "Git Atlas cannot undo \"\(last.subject)\".", bundle: .module)) }

  var target = previous
  if last.kind == .rebase {
    let step = rebaseStep(last.subject)
    if step != "finish" && step != "abort" { return none(String(localized: "A rebase is in progress. Continue or abort it from the Changes tab.", bundle: .module)) }
    guard let origin = beforeRebase(entries) else { return none(String(localized: "The start of that rebase is no longer in the reflog.", bundle: .module)) }
    target = origin
  }
  if target.hash == last.hash { return none(String(localized: "The last action did not move anything.", bundle: .module)) }

  if last.kind == .commit {
    let detail = String(localized: "The commit \"\(reflogEntryText(.commit, last.subject))\" is removed from the branch. Its changes stay staged, so nothing is lost.", bundle: .module)
    return (UndoPlan(mode: .soft, title: String(localized: "Undo commit", bundle: .module), detail: detail, hash: target.hash, ref: nil), nil)
  }
  if last.kind == .amend {
    let detail = String(localized: "The commit goes back to how it was before the amend. The amended changes stay staged, so nothing is lost.", bundle: .module)
    return (UndoPlan(mode: .soft, title: String(localized: "Undo amend", bundle: .module), detail: detail, hash: target.hash, ref: nil), nil)
  }
  let (title, detail) = keepPlan(last.kind, target.hash)
  return (UndoPlan(mode: .keep, title: title, detail: detail, hash: target.hash, ref: nil), nil)
}

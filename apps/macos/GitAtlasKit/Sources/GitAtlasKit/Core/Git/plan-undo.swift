import Foundation

private func none(_ reason: String) -> (plan: UndoPlan?, reason: String?) { (nil, reason) }

private let keepTitle: [ReflogKind: String] = [
  .merge: "Undo merge", .pull: "Undo pull", .reset: "Undo reset", .cherryPick: "Undo cherry-pick", .revert: "Undo revert", .rebase: "Undo rebase",
]

private func keepDetail(_ title: String, _ hash: String) -> String {
  let what = title.replacingOccurrences(of: "Undo ", with: "")
  return "The branch goes back to \(shortHash(hash)), where it was before the \(what). Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while."
}

private func planCheckout(_ entry: ReflogEntry, before: ReflogEntry) -> (plan: UndoPlan?, reason: String?) {
  guard let move = checkoutMove(entry.subject) else { return none("Git Atlas cannot undo \"\(entry.subject)\".") }
  let detached = isFullHash(move.from)
  let place = detached ? shortHash(move.from) : move.from
  return (UndoPlan(mode: .checkout, title: "Undo checkout", detail: "Switch back to \(place). Your commits do not change.", hash: before.hash, ref: detached ? nil : move.from), nil)
}

// The first entry of the rebase that `entries[0]` finished, so the branch can go back to where it was before it.
private func beforeRebase(_ entries: [ReflogEntry]) -> ReflogEntry? {
  guard let start = entries.firstIndex(where: { rebaseStep($0.subject) == "start" }) else { return nil }
  return start + 1 < entries.count ? entries[start + 1] : nil
}

// Works out what undoing the newest reflog entry means, from the reflog alone.
public func planUndo(_ entries: [ReflogEntry]) -> (plan: UndoPlan?, reason: String?) {
  guard let last = entries.first else { return none("There is no history yet.") }
  guard entries.count > 1 else { return none("This is the first entry of the history, so there is nothing before it.") }
  let previous = entries[1]
  if last.kind == .checkout { return planCheckout(last, before: previous) }
  if last.kind == .other { return none("Git Atlas cannot undo \"\(last.subject)\".") }

  var target = previous
  if last.kind == .rebase {
    let step = rebaseStep(last.subject)
    if step != "finish" && step != "abort" { return none("A rebase is in progress. Continue or abort it from the Changes tab.") }
    guard let origin = beforeRebase(entries) else { return none("The start of that rebase is no longer in the reflog.") }
    target = origin
  }
  if target.hash == last.hash { return none("The last action did not move anything.") }

  if last.kind == .commit {
    let detail = "The commit \"\(reflogEntryText(.commit, last.subject))\" is removed from the branch. Its changes stay staged, so nothing is lost."
    return (UndoPlan(mode: .soft, title: "Undo commit", detail: detail, hash: target.hash, ref: nil), nil)
  }
  if last.kind == .amend {
    let detail = "The commit goes back to how it was before the amend. The amended changes stay staged, so nothing is lost."
    return (UndoPlan(mode: .soft, title: "Undo amend", detail: detail, hash: target.hash, ref: nil), nil)
  }
  let title = keepTitle[last.kind] ?? "Undo"
  return (UndoPlan(mode: .keep, title: title, detail: keepDetail(title, target.hash), hash: target.hash, ref: nil), nil)
}

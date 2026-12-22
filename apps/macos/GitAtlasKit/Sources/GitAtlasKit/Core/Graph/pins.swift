// Pins a commit with a note, or removes the pin when the note is nil; the newest pin comes first.
// Editing a note keeps the pin where it was, and a new pin is strictly later than the newest, so two made in one millisecond keep their order.
public func settingPin(_ pins: [Pin], hash: String, subject: String, note: String?, now: Double) -> [Pin] {
  let others = pins.filter { $0.hash != hash }
  guard let note else { return others }
  let time = pins.first { $0.hash == hash }?.time ?? max(now, (others.first?.time ?? 0) + 1)
  return ([Pin(hash: hash, subject: subject, note: note, time: time)] + others).sorted { $0.time > $1.time }
}

// The eye on a branch in the side panel: is it drawn in the graph?
public func isBranchVisible(_ filter: BranchFilter, _ name: String) -> Bool {
  switch filter {
  case .all: true
  case .only(let names): names.contains(name)
  }
}

// Hides a branch or shows it again. Every branch visible again is the same as no filter, so it goes back to `.all`.
public func togglingBranch(_ filter: BranchFilter, _ name: String, among all: [String]) -> BranchFilter {
  var visible = Set(all.filter { isBranchVisible(filter, $0) })
  if visible.contains(name) { visible.remove(name) } else { visible.insert(name) }
  return visible.count == all.count ? .all : .only(all.filter(visible.contains))
}

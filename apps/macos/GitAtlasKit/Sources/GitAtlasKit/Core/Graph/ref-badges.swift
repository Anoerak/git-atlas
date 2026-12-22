struct BadgeIndex {
  var refs: [String: [RefRecord]]
  var stashes: [String: [StashRecord]]
  var detachedHash: String?
}

func indexBadges(_ data: RefsData, showTags: Bool, showStashes: Bool) -> BadgeIndex {
  var refs: [String: [RefRecord]] = [:]
  for ref in data.branches + data.remotes + (showTags ? data.tags : []) { refs[ref.hash, default: []].append(ref) }
  var stashes: [String: [StashRecord]] = [:]
  if showStashes { for stash in data.stashes { stashes[stash.base, default: []].append(stash) } }
  return BadgeIndex(refs: refs, stashes: stashes, detachedHash: data.head.name == nil ? data.head.hash : nil)
}

func badgesFor(_ hash: String, _ index: BadgeIndex) -> [RefBadge] {
  let here = index.refs[hash] ?? []
  let remoteNames = Set(here.filter { $0.kind == .remote }.map(\.name))
  var paired = Set<String>()
  var badges: [RefBadge] = []

  if index.detachedHash == hash { badges.append(RefBadge(label: "HEAD", kind: .head, both: false, remote: nil)) }
  for ref in here where ref.kind == .branch {
    let both = ref.upstream.map { remoteNames.contains($0) } ?? false
    if both, let upstream = ref.upstream { paired.insert(upstream) }
    badges.append(RefBadge(label: ref.name, kind: ref.current ? .head : .local, both: both, remote: nil))
  }
  for ref in here where ref.kind == .remote && !paired.contains(ref.name) { badges.append(RefBadge(label: ref.name, kind: .remote, both: false, remote: ref.remote)) }
  for ref in here where ref.kind == .tag { badges.append(RefBadge(label: ref.name, kind: .tag, both: false, remote: nil)) }
  for stash in index.stashes[hash] ?? [] { badges.append(RefBadge(label: stash.ref, kind: .stash, both: false, remote: nil)) }
  // Heads first, the rest in the order they were added: a partition, not a sort, because a sort need not be stable.
  return badges.filter { $0.kind == .head } + badges.filter { $0.kind != .head }
}

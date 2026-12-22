struct RowsInput {
  var commits: [CommitRecord]
  var refs: RefsData
  var wip: WipSummary?
  var hasMore: Bool
  var showTags: Bool
  var showStashes: Bool
  // Lays the graph out with the first parent of each commit only, to match a log that was asked for first parents.
  var firstParent = false
  var avatarKey: @Sendable (String) -> String
}

func buildGraphRows(_ input: RowsInput) -> GraphData {
  let headHash = input.refs.head.hash
  var entries = input.commits.map { LayoutEntry(hash: $0.hash, parents: input.firstParent ? Array($0.parents.prefix(1)) : $0.parents, wip: false) }
  let wipParents = headHash.map { [$0] } ?? []
  if input.wip != nil { entries.insert(LayoutEntry(hash: wipHash, parents: wipParents, wip: true), at: 0) }

  let layout = layoutGraph(entries)
  let index = indexBadges(input.refs, showTags: input.showTags, showStashes: input.showStashes)
  let offset = input.wip == nil ? 0 : 1
  var rows: [GraphRow] = []

  if let wip = input.wip {
    rows.append(GraphRow(hash: wipHash, parents: wipParents, subject: "", authorName: "", avatar: "", authorTime: 0, badges: [], lane: layout.rows[0], wip: wip))
  }
  for (i, commit) in input.commits.enumerated() {
    rows.append(GraphRow(hash: commit.hash, parents: commit.parents, subject: commit.subject, authorName: commit.authorName, avatar: input.avatarKey(commit.authorEmail), authorTime: commit.authorTime, badges: badgesFor(commit.hash, index), lane: layout.rows[i + offset], wip: nil))
  }
  return GraphData(rows: rows, laneCount: layout.laneCount, hasMore: input.hasMore, headHash: headHash, headName: input.refs.head.name)
}

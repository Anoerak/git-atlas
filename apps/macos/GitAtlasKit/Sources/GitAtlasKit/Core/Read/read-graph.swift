private func readWip(_ git: GitRunner) async throws -> WipSummary? {
  let status = try await readParsedStatus(git)
  let changed = status.changed.count + status.conflicted.count
  return status.staged.count + changed + status.untracked.count == 0 ? nil : WipSummary(staged: status.staged.count, changed: changed, untracked: status.untracked.count)
}

public func readGraph(_ git: GitRunner, filter: GraphFilter, limit: Int) async throws -> GraphData {
  // An unborn branch has no commits, which git reports as an error.
  async let logText = git.probe(buildLogArgs(filter, limit: limit))
  async let refs = readRefs(git)
  async let wip = readWip(git)
  let all = parseLog(await logText ?? "")
  return buildGraphRows(RowsInput(commits: Array(all.prefix(limit)), refs: try await refs, wip: try await wip, hasMore: all.count > limit, showTags: filter.tags, showStashes: filter.stashes, firstParent: filter.firstParent, avatarKey: avatarKey))
}

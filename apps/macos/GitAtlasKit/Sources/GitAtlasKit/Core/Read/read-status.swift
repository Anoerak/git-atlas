private let statusArgs = ["status", "--porcelain=v2", "-z", "--branch", "--untracked-files=all"]

func readParsedStatus(_ git: GitRunner) async throws -> ParsedStatus {
  parseStatus(try await git.run(statusArgs))
}

public func readStatus(_ git: GitRunner) async throws -> StatusData {
  async let parsedStatus = readParsedStatus(git)
  async let unstagedStats = git.run(["diff", "--numstat", "-z", "--no-ext-diff"])
  async let stagedStats = git.run(["diff", "--cached", "--numstat", "-z", "--no-ext-diff"])
  async let operation = readOperation(git)
  async let fetchedAt = readFetchedAt(git)
  let parsed = try await parsedStatus
  let kind = await operation
  let rebase = kind == .rebase ? await readRebaseProgress(git, conflicted: parsed.conflicted.count) : nil
  return StatusData(
    branch: parsed.branch, upstream: parsed.upstream, ahead: parsed.ahead, behind: parsed.behind, headHash: parsed.headHash,
    operation: kind, rebase: rebase, fetchedAt: await fetchedAt,
    staged: withStats(parsed.staged, parseNumstat(try await stagedStats)),
    changed: withStats(parsed.changed, parseNumstat(try await unstagedStats)),
    untracked: parsed.untracked, conflicted: parsed.conflicted
  )
}

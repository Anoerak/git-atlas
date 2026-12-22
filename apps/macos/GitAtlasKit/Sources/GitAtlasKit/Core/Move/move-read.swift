import Foundation

private extension String { var tidy: String { trimmingCharacters(in: .whitespacesAndNewlines) } }

private func listed(_ git: GitRunner, _ range: String) async throws -> (commits: [PlanCommit], count: Int) {
  async let text = git.run(["log", "--format=%H%x1f%s", "--max-count=\(planListLength)", range, "--"])
  async let count = git.run(["rev-list", "--count", range, "--"])
  let commits = try await text.split(separator: "\n").map { line -> PlanCommit in
    let parts = line.components(separatedBy: "\u{1f}")
    return PlanCommit(hash: parts[0], subject: parts.count > 1 ? parts[1] : "")
  }
  return (commits, Int(try await count.tidy) ?? 0)
}

private func kindOf(_ from: String, _ to: String, adds: Int, leaves: Int) -> MoveKind {
  if from == to { return .same }
  if leaves == 0 { return .forward }
  return adds == 0 ? .back : .diverged
}

private func upstreamOf(_ git: GitRunner, _ branch: String) async -> MoveUpstream? {
  guard let ref = await git.probe(["for-each-ref", "--format=%(upstream)", "refs/heads/\(branch)"])?.tidy, !ref.isEmpty,
    let hash = await git.probe(["rev-parse", "--verify", "-q", ref])?.tidy, !hash.isEmpty else { return nil }
  return MoveUpstream(name: ref.replacingOccurrences(of: "refs/remotes/", with: "", options: .anchored), hash: hash)
}

// What moving `branch` to `to` would do, worked out without touching anything.
public func readMovePlan(_ git: GitRunner, branch: String, to: String) async throws -> MovePlan {
  async let from = git.run(["rev-parse", "--verify", "refs/heads/\(branch)"])
  async let target = git.run(["rev-parse", "--verify", "\(to)^{commit}"])
  async let head = currentBranch(git)
  async let status = readStatus(git)
  async let upstream = upstreamOf(git, branch)
  let tip = try await from.tidy
  let hash = try await target.tidy
  async let adds = listed(git, "\(tip)..\(hash)")
  async let leaves = listed(git, "\(hash)..\(tip)")
  async let subject = git.run(["show", "-s", "--format=%s", hash, "--"])
  let (added, left) = (try await adds, try await leaves)
  let state = try await status
  return MovePlan(
    branch: branch, current: await head == branch, from: tip, to: hash, subject: try await subject.tidy,
    kind: kindOf(tip, hash, adds: added.count, leaves: left.count), adds: added.commits, addCount: added.count,
    leaves: left.commits, leaveCount: left.count, upstream: await upstream,
    uncommitted: state.staged.count + state.changed.count + state.untracked.count + state.conflicted.count)
}

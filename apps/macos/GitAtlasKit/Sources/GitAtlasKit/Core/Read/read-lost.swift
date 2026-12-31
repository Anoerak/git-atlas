import Foundation

// Lost and Found: commits that no branch, tag, remote branch, stash or HEAD reaches any more, after a hard reset, a deleted branch,
// an amend or a rebase. The reflogs still remember most of them for a while, and reading every object finds the rest.

// Commits read in one search, tips shown and files listed for one commit. A repository with more shows the newest.
private let lostCommitLimit = 2000
let lostTipLimit = 200
let lostFileLimit = 200
private let lostFormat = "--format=%H%x1f%P%x1f%at%x1f%an%x1f%s"
// Reading every object of a big repository can take minutes.
private let deepTimeout: TimeInterval = 900

public struct LostCommit: Equatable, Sendable {
  public var hash: String
  public var parents: [String]
  public var time: Int
  public var author: String
  public var subject: String
}

// The newest commit of a lost line of history: what a branch would be made to point at to keep the line.
public struct LostTip: Equatable, Sendable, Identifiable {
  public var commit: LostCommit
  // Commits of the line that are lost, this one included.
  public var commits: Int
  public var id: String { commit.hash }
}

public struct LostDetail: Equatable, Sendable {
  public var message: String
  // Against the first parent. Empty for a merge.
  public var files: [FileChange]
  public var more: Int
  public var merge: Bool
}

func parseLost(_ text: String) -> [LostCommit] {
  text.components(separatedBy: "\n").compactMap { line in
    let fields = line.components(separatedBy: "\u{1f}")
    guard fields.count >= 5, fields[0].count >= 7, fields[0].allSatisfy(\.isHexDigit), let time = Int(fields[2]) else { return nil }
    return LostCommit(hash: fields[0], parents: fields[1].split(separator: " ").map(String.init), time: time, author: fields[3], subject: fields[4])
  }
}

// A tip is a commit that no other commit of the set has as a parent; its count is every commit of the set it reaches. Newest first.
func lostTips(_ commits: [LostCommit]) -> [LostTip] {
  let byHash = Dictionary(commits.map { ($0.hash, $0) }, uniquingKeysWith: { first, _ in first })
  let parents = Set(commits.flatMap(\.parents))
  let tips = commits.filter { !parents.contains($0.hash) }.sorted { ($1.time, $0.hash) < ($0.time, $1.hash) }
  return tips.prefix(lostTipLimit).map { tip in
    var seen: Set<String> = []
    var stack = [tip.hash]
    while let hash = stack.popLast() {
      guard let commit = byHash[hash], seen.insert(hash).inserted else { continue }
      stack += commit.parents
    }
    return LostTip(commit: tip, commits: seen.count)
  }
}

private func words(_ text: String?) -> [String] { (text ?? "").split(whereSeparator: \.isWhitespace).map(String.init) }

// A stash is alive while it is on the list, and only the newest is a ref.
private func stashHashes(_ git: GitRunner) async -> [String] { words(await git.probe(["reflog", "show", "--format=%H", "refs/stash", "--"])) }

// HEAD of this and of every other worktree. An unborn branch reads as all zeros.
private func worktreeHeads(_ git: GitRunner) async -> [String] {
  let listed = await git.probe(["worktree", "list", "--porcelain"]) ?? ""
  return listed.components(separatedBy: "\n").filter { $0.hasPrefix("HEAD ") }.map { String($0.dropFirst(5)) }.filter { !$0.allSatisfy { $0 == "0" } }
}

// What the reflogs remember: commits some reflog reaches and nothing live does.
public func readLost(_ git: GitRunner) async throws -> [LostTip] {
  let alive = await stashHashes(git) + worktreeHeads(git)
  let args = ["log", lostFormat, "--max-count=\(lostCommitLimit)", "--reflog", "--not", "--branches", "--tags", "--remotes"] + alive + ["--"]
  return lostTips(parseLost(try await git.run(args)))
}

// Every unreachable commit, which also finds what the reflogs forgot. It reads every object; cancelling the task stops it.
public func readLostDeep(_ git: GitRunner) async throws -> [LostTip] {
  let listed = try await git.run(["fsck", "--unreachable", "--no-reflogs", "--no-progress"], timeout: deepTimeout)
  var found = listed.components(separatedBy: "\n").compactMap { line -> String? in
    let parts = words(line)
    return parts.count == 3 && parts[0] == "unreachable" && parts[1] == "commit" ? parts[2] : nil
  }
  // Without reflogs git calls every stash but the newest unreachable.
  let stashes = await stashHashes(git)
  if !stashes.isEmpty {
    let kept = Set(words(await git.probe(["rev-list"] + stashes + ["--not", "--branches", "--tags", "--remotes", "--"])))
    found.removeAll { kept.contains($0) }
  }
  guard !found.isEmpty else { return [] }
  try Task.checkCancellation()
  // "--max-count" goes first: after "--no-walk" git would take it as a request to walk.
  let log = try await git.run(["log", "--max-count=\(lostCommitLimit)", "--no-walk=sorted", "--stdin", lostFormat], stdin: found.joined(separator: "\n"))
  return lostTips(parseLost(log))
}

public func readLostDetail(_ git: GitRunner, hash: String) async throws -> LostDetail {
  async let message = git.run(["show", "--no-patch", "--format=%B", hash, "--"])
  async let parents = git.run(["show", "--no-patch", "--format=%P", hash, "--"])
  let merge = words(try await parents).count > 1
  var files: [FileChange] = []
  if !merge {
    // Status and path take turns, separated by NUL.
    let fields = try await git.run(["diff-tree", "--root", "--no-commit-id", "--name-status", "-r", "-z", hash, "--"]).components(separatedBy: "\0")
    for index in stride(from: 0, to: fields.count - 1, by: 2) {
      let status = ChangeStatus(rawValue: String(fields[index].prefix(1))) ?? .M
      files.append(FileChange(path: fields[index + 1], status: status, additions: nil, deletions: nil))
    }
  }
  return LostDetail(message: try await message.trimmingCharacters(in: .whitespacesAndNewlines), files: Array(files.prefix(lostFileLimit)),
                    more: max(0, files.count - lostFileLimit), merge: merge)
}

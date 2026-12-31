import Foundation

public struct ContainingRefs: Equatable, Sendable {
  public var branches: [String] = []
  public var remotes: [String] = []
  public var tags: [String] = []
}

// Output of `git for-each-ref --contains <commit> --format=%(refname)`, sorted into branches, remote branches and tags.
func parseContaining(_ output: String) -> ContainingRefs {
  var found = ContainingRefs()
  for raw in output.components(separatedBy: "\n") {
    let line = raw.trimmingCharacters(in: .whitespaces)
    if line.hasPrefix("refs/heads/") { found.branches.append(String(line.dropFirst("refs/heads/".count))) }
    else if line.hasPrefix("refs/remotes/") && !line.hasSuffix("/HEAD") { found.remotes.append(String(line.dropFirst("refs/remotes/".count))) }
    else if line.hasPrefix("refs/tags/") { found.tags.append(String(line.dropFirst("refs/tags/".count))) }
  }
  return found
}

// The hover card of a commit: its detail and files, and the branches and tags that reach it.
public struct CommitCard: Sendable {
  public var view: CommitView
  public var refs: ContainingRefs
}

public func readCommitCard(_ git: GitRunner, hash: String) async throws -> CommitCard {
  async let view = readCommit(git, hash: hash)
  async let refs = git.probe(["for-each-ref", "--contains", hash, "--format=%(refname)", "refs/heads", "refs/remotes", "refs/tags"])
  return CommitCard(view: try await view, refs: parseContaining(await refs ?? ""))
}

public let activityDays = 14
let activityStepDays = 2

// Commits per two-day step over the last 14 days, oldest first.
func bucketActivity(_ times: [Int], now: Int) -> [Int] {
  let steps = Int((Double(activityDays) / Double(activityStepDays)).rounded(.up))
  var counts = Array(repeating: 0, count: steps)
  for time in times {
    let age = Int(((Double(now - time)) / Double(86_400 * activityStepDays)).rounded(.down))
    if age >= 0 && age < steps { counts[steps - 1 - age] += 1 }
  }
  return counts
}

public struct BranchTrack: Equatable, Sendable {
  public var name: String
  public var ahead: Int
  public var behind: Int
  // The remote branch the local one followed is gone.
  public var gone: Bool
}

// The numbers of `%(upstream:track)` and whether the remote branch the local one followed is gone.
func parseTrackState(_ text: String) -> (ahead: Int, behind: Int, gone: Bool) {
  let counts = parseTrack(text)
  return (counts.ahead, counts.behind, text.firstMatch(of: /\bgone\b/) != nil)
}

public struct LocalState: Equatable, Sendable {
  public var staged: Int
  public var changed: Int
  public var untracked: Int
  public var stashes: Int
}

// What a trial merge of the branch into the main branch says.
public enum MergeCheck: Sendable, Equatable {
  case itself, unknown, merged, clean, conflict
}

// What the hover card of a branch shows: its last commit, where it stands against its upstream and against the main branch, and a trial merge.
public struct BranchCard: Sendable {
  public var name: String
  public var isRemote: Bool
  public var current: Bool
  public var hash: String
  public var subject: String
  public var author: String
  public var time: Int
  public var upstream: BranchTrack?
  public var local: LocalState?
  public var activity: [Int]
  public var activityTotal: Int
  public var base: String?
  public var baseAhead: Int?
  public var baseBehind: Int?
  // When its oldest commit that the base lacks was made.
  public var startedTime: Int?
  public var merge: MergeCheck
  public var conflicts: [String]
}

private let startedScan = 500

private func mergeCheck(_ git: GitRunner, base: String?, remotes: [String], name: String, hash: String, ahead: Int?) async -> (MergeCheck, [String]) {
  guard let base else { return (.unknown, []) }
  if name == base || name == baseName(of: base, remoteNames: remotes) { return (.itself, []) }
  if ahead == 0 { return (.merged, []) }
  let trial = await tryMerge(git, base, hash)
  if !trial.supported || trial.error != nil { return (.unknown, []) }
  return trial.conflicts.isEmpty ? (.clean, []) : (.conflict, trial.conflicts)
}

private func against(_ git: GitRunner, _ base: String, _ hash: String) async -> (ahead: Int, behind: Int)? {
  let text = await git.probe(["rev-list", "--left-right", "--count", "\(base)...\(hash)", "--"])
  let pair = (text ?? "").trimmingCharacters(in: .whitespacesAndNewlines).split(whereSeparator: \.isWhitespace).compactMap { Int($0) }
  return pair.count == 2 ? (ahead: pair[1], behind: pair[0]) : nil
}

// `name` is as the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
public func readBranchCard(_ git: GitRunner, name: String, now: Int = Int(Date().timeIntervalSince1970)) async throws -> BranchCard {
  let isLocal = await git.probe(["rev-parse", "--verify", "-q", "refs/heads/\(name)"]) != nil
  let fields = ["%(objectname)", "%(upstream:short)", "%(upstream:track)", "%(committerdate:unix)", "%(authorname)", "%(subject)", "%(HEAD)"].joined(separator: "%1f")
  let text = try await git.run(["for-each-ref", "--format=\(fields)", "\(isLocal ? "refs/heads/" : "refs/remotes/")\(name)"])
  let parts = text.trimmingCharacters(in: .newlines).components(separatedBy: "\u{1f}")
  guard parts.count >= 7, !parts[0].isEmpty else { throw ActionRefused(message: String(localized: "Branch \(name) was not found.", bundle: .module)) }
  let current = parts[6] == "*"
  let remotes = (await git.probe(["remote"]) ?? "").components(separatedBy: "\n").filter { !$0.isEmpty }
  let base = await detectBase(git, wanted: nil, remotes: remotes)
  let counts: (ahead: Int, behind: Int)? = if let base, base != name { await against(git, base, parts[0]) } else { nil }
  let behindMain = counts?.ahead
  // The branch's own commits; the main branch itself counts everything it has.
  let range = base.flatMap { base in counts != nil && base != name ? "\(base)..\(parts[0])" : nil } ?? parts[0]
  async let recent = git.probe(["log", "--format=%at", "--since=\(now - activityDays * 86_400)", "--max-count=2000", range, "--"])
  async let state = current ? localState(git) : nil
  async let started = (base != nil && (behindMain ?? 0) > 0) ? git.probe(["log", "--format=%at", "--max-count=\(startedScan)", "\(base!)..\(parts[0])", "--"]) : nil
  async let check = mergeCheck(git, base: base, remotes: remotes, name: name, hash: parts[0], ahead: behindMain)
  let times = (await recent ?? "").components(separatedBy: "\n").compactMap { Int($0) }
  let activity = bucketActivity(times, now: now)
  var upstream: BranchTrack?
  if !parts[1].isEmpty {
    let track = parseTrackState(parts[2])
    upstream = BranchTrack(name: parts[1], ahead: track.ahead, behind: track.behind, gone: track.gone)
  }
  return BranchCard(name: name, isRemote: !isLocal, current: current, hash: parts[0], subject: parts[5], author: parts[4], time: Int(parts[3]) ?? 0,
                    upstream: upstream, local: await state, activity: activity, activityTotal: activity.reduce(0, +),
                    base: base, baseAhead: counts?.ahead, baseBehind: counts?.behind,
                    startedTime: (await started ?? "").components(separatedBy: "\n").filter { !$0.isEmpty }.last.flatMap { Int($0) },
                    merge: await check.0, conflicts: await check.1)
}

private func localState(_ git: GitRunner) async -> LocalState? {
  async let status = try? readStatus(git)
  async let stashes = git.probe(["stash", "list"])
  guard let status = await status else { return nil }
  let count = (await stashes ?? "").components(separatedBy: "\n").filter { !$0.isEmpty }.count
  return LocalState(staged: status.staged.count, changed: status.changed.count + status.conflicted.count, untracked: status.untracked.count, stashes: count)
}

import Foundation

public struct RebaseDefaults: Sendable {
  public var autostash: Bool
  public var backup: Bool
  public var forcePushAllowed: Bool
  public init(autostash: Bool = true, backup: Bool = true, forcePushAllowed: Bool = true) {
    self.autostash = autostash
    self.backup = backup
    self.forcePushAllowed = forcePushAllowed
  }
}

// What the editor needs to start: the commits of the branch above the base, newest first.
public struct RebaseSource: Equatable, Sendable {
  public var branch: String
  public var headHash: String
  // What the user chose to rebase onto, as typed (a branch name or a hash).
  public var label: String
  public var base: RebaseCommit
  public var commits: [RebaseCommit]
  public var upstream: String?
  // Tracked changes that autostash would put away, and files it leaves where they are.
  public var stashable: Int
  public var untracked: Int
  public var autoSquash: Bool
  public var autostash: Bool
  public var backup: Bool
  public var backupName: String
  // Why the editor cannot open for this base; the rest of the fields are then empty.
  public var error: String?

  static func failed(branch: String, head: String, label: String, error: String, defaults: RebaseDefaults) -> RebaseSource {
    let nobody = RebaseCommit(hash: "", subject: "", body: "", authorName: "", authorEmail: "", authorTime: 0, avatar: "", kind: .pick, pushed: false, files: 0, additions: 0, deletions: 0, badges: [])
    return RebaseSource(branch: branch, headHash: head, label: label, base: nobody, commits: [], upstream: nil, stashable: 0, untracked: 0, autoSquash: false, autostash: defaults.autostash, backup: defaults.backup, backupName: "", error: error)
  }
}

private let field = "\u{1f}", record = "\u{1e}"
private let format = ["%m", "%H", "%P", "%an", "%ae", "%at", "%s", "%b"].joined(separator: "%x1f") + "%x1e"
// Newest first; `=` marks the commits whose change the base has already, `>` the others.
private let rangeFlags = ["--topo-order", "--cherry-mark", "--right-only"]

private struct Row {
  var mark: String
  var parents: Int
  var commit: RebaseCommit
}

private func parseRows(_ output: String) -> [Row] {
  var rows: [Row] = []
  for part in output.components(separatedBy: record) {
    let text = part.hasPrefix("\n") ? String(part.dropFirst()) : part
    let fields = text.components(separatedBy: field)
    guard fields.count >= 7, !fields[1].isEmpty else { continue }
    let body = fields.dropFirst(7).joined(separator: field).trimmingCharacters(in: .whitespacesAndNewlines)
    let commit = RebaseCommit(
      hash: fields[1], subject: fields[6], body: body, authorName: fields[3], authorEmail: fields[4], authorTime: Int(fields[5]) ?? 0,
      avatar: avatarKey(fields[4]), kind: .pick, pushed: false, files: 0, additions: 0, deletions: 0, badges: [])
    rows.append(Row(mark: fields[0], parents: fields[2].isEmpty ? 0 : fields[2].components(separatedBy: " ").count, commit: commit))
  }
  return rows
}

private struct Stat { var files = 0, additions = 0, deletions = 0 }

// `git log --numstat` with a marker line per commit.
private func parseStats(_ output: String) -> [String: Stat] {
  var stats: [String: Stat] = [:]
  for block in output.components(separatedBy: record) {
    let lines = block.components(separatedBy: "\n").filter { !$0.isEmpty }
    guard let hash = lines.first else { continue }
    var stat = Stat()
    for line in lines.dropFirst() {
      let parts = line.components(separatedBy: "\t")
      stat.files += 1
      stat.additions += Int(parts[0]) ?? 0
      if parts.count > 1 { stat.deletions += Int(parts[1]) ?? 0 }
    }
    stats[hash] = stat
  }
  return stats
}

private func kind(of row: Row) -> RebaseKind { row.parents > 1 ? .merge : row.mark == "=" ? .upstream : .pick }

public func freeBackupName(_ git: GitRunner, branch: String) async -> String {
  var attempt = 1
  while true {
    let name = "\(branch)-before-rebase\(attempt == 1 ? "" : "-\(attempt)")"
    if await git.probe(["rev-parse", "--verify", "--quiet", "refs/heads/\(name)"]) == nil { return name }
    attempt += 1
  }
}

public func readRebaseSource(_ git: GitRunner, onto: String, defaults: RebaseDefaults = RebaseDefaults()) async throws -> RebaseSource {
  let trim = { (text: String?) in text?.trimmingCharacters(in: .whitespacesAndNewlines) }
  let branch = trim(await git.probe(["symbolic-ref", "--short", "-q", "HEAD"])) ?? ""
  let headHash = trim(await git.probe(["rev-parse", "--verify", "-q", "HEAD"])) ?? ""
  func fail(_ text: String) -> RebaseSource { .failed(branch: branch, head: headHash, label: onto, error: text, defaults: defaults) }
  // A stopped rebase leaves HEAD detached, so the operation has to be named before the missing branch is.
  if let operation = await readOperation(git) { return fail(String(localized: "A \(operation.localizedName) is in progress. Finish or abort it before starting a rebase.", bundle: .module)) }
  if branch.isEmpty { return fail(String(localized: "Check out a branch before rebasing it.", bundle: .module)) }
  guard let ontoHash = trim(await git.probe(["rev-parse", "--verify", "--quiet", "\(onto)^{commit}"])), !ontoHash.isEmpty else { return fail(String(localized: "\(onto) is not a commit of this repository.", bundle: .module)) }
  if ontoHash == headHash { return fail(String(localized: "\(branch) is already at \(onto), so there is nothing to rebase.", bundle: .module)) }

  let range = rangeFlags + ["\(ontoHash)...\(headHash)"]
  let count = Int(trim(try await git.run(["rev-list", "--count", "--right-only", "\(ontoHash)...\(headHash)"])) ?? "") ?? 0
  if count > maxRebaseCommits { return fail(String(localized: "\(count) commits sit above \(onto). Choose a base closer to the branch: the editor handles up to \(maxRebaseCommits).", bundle: .module)) }

  let upstream = trim(await git.probe(["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])).flatMap { $0.isEmpty ? nil : $0 }
  async let log = git.run(["log"] + range + ["--format=\(format)", "--"])
  async let numstat = git.run(["log"] + range + ["--no-merges", "--numstat", "--format=\(record)%H", "--"])
  async let baseLog = git.run(["log", "-1", "--format=\(format)", ontoHash, "--"])
  async let refs = readRefs(git)
  async let status = readParsedStatus(git)
  async let pushedText: String? = upstream == nil ? nil : git.probe(["rev-list", upstream!, "^\(ontoHash)"])
  async let autoSquash = git.probe(["config", "--type=bool", "--get", "rebase.autoSquash"])
  async let backupName = freeBackupName(git, branch: branch)
  let rows = parseRows(try await log)
  if !rows.contains(where: { kind(of: $0) == .pick }) { return fail(String(localized: "\(branch) has no commit that \(onto) lacks, so there is nothing to rebase.", bundle: .module)) }

  let index = indexBadges(try await refs, showTags: true, showStashes: false)
  let stats = parseStats(try await numstat)
  let pushed = Set((await pushedText ?? "").components(separatedBy: "\n").filter { !$0.isEmpty })
  func build(_ row: Row, _ kind: RebaseKind, _ wasPushed: Bool) -> RebaseCommit {
    var commit = row.commit
    let stat = stats[commit.hash] ?? Stat()
    commit.kind = kind
    commit.pushed = wasPushed
    commit.files = stat.files
    commit.additions = stat.additions
    commit.deletions = stat.deletions
    commit.badges = badgesFor(commit.hash, index)
    return commit
  }
  guard let baseRow = parseRows(try await baseLog).first else { return fail(String(localized: "\(onto) is not a commit of this repository.", bundle: .module)) }
  let parsed = try await status
  return RebaseSource(
    branch: branch, headHash: headHash, label: onto, base: build(baseRow, .pick, false),
    commits: rows.map { build($0, kind(of: $0), pushed.contains($0.commit.hash)) },
    upstream: upstream, stashable: parsed.staged.count + parsed.changed.count, untracked: parsed.untracked.count,
    autoSquash: trim(await autoSquash) == "true", autostash: defaults.autostash, backup: defaults.backup, backupName: await backupName, error: nil)
}

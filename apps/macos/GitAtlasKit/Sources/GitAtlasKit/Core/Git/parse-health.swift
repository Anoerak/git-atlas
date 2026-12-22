import Foundation

private let heads = "refs/heads/"
private let remotesPrefix = "refs/remotes/"
private let day = 86400

let healthFormat = ["%(refname)", "%(objectname)", "%(upstream)", "%(upstream:track)", "%(worktreepath)", "%(committerdate:unix)", "%(authorname)", "%(HEAD)"].joined(separator: "%1f")

func countsFormat(_ base: String) -> String { "%(refname)%1f%(ahead-behind:\(base))" }

struct AheadBehind: Equatable { var ahead: Int; var behind: Int }

// Output of for-each-ref with `%(ahead-behind:<base>)`: "<refname> <ahead> <behind>" per line, fields split by the unit separator.
func parseCounts(_ output: String) -> [String: AheadBehind] {
  var counts: [String: AheadBehind] = [:]
  for line in output.components(separatedBy: "\n") {
    let fields = line.components(separatedBy: "\u{1F}")
    guard fields.count > 1, !fields[0].isEmpty else { continue }
    let pair = fields[1].components(separatedBy: " ").compactMap { Int($0) }
    if pair.count == 2 { counts[fields[0]] = AheadBehind(ahead: pair[0], behind: pair[1]) }
  }
  return counts
}

struct HealthInput {
  var remoteNames: [String]
  // Full names of the refs whose commits are all in the base.
  var merged: Set<String>
  // Nil when git is too old to count (before 2.41).
  var counts: [String: AheadBehind]?
  // The local name of the main branch, such as "main".
  var baseName: String?
  var now: Int
}

func parseHealth(_ output: String, _ input: HealthInput) -> [HealthBranch] {
  var branches: [HealthBranch] = []
  for line in output.components(separatedBy: "\n") {
    let f = line.components(separatedBy: "\u{1F}")
    guard f.count >= 8, !f[0].isEmpty, !f[1].isEmpty else { continue }
    let (fullName, hash, upstream, track, worktree, author, head) = (f[0], f[1], f[2], f[3], f[4], f[6], f[7])
    let local = fullName.hasPrefix(heads)
    var remote: String?
    var shortName = local ? String(fullName.dropFirst(heads.count)) : ""
    if !local {
      guard fullName.hasPrefix(remotesPrefix), let parts = splitRemote(String(fullName.dropFirst(remotesPrefix.count)), remoteNames: input.remoteNames), parts.branch != "HEAD" else { continue }
      remote = parts.remote
      shortName = parts.branch
    }
    let current = head == "*"
    let merged = input.merged.contains(fullName)
    let gone = local && track.range(of: #"\bgone\b"#, options: .regularExpression) != nil
    let counts = input.counts?[fullName]
    let seconds = Int(f[5]) ?? 0
    branches.append(HealthBranch(
      fullName: fullName, name: local ? shortName : String(fullName.dropFirst(remotesPrefix.count)), kind: local ? .branch : .remote, remote: remote,
      hash: hash, time: seconds, author: author, ahead: counts?.ahead, behind: counts?.behind,
      upstream: upstream.isEmpty ? nil : (upstream.hasPrefix(remotesPrefix) ? String(upstream.dropFirst(remotesPrefix.count)) : upstream),
      merged: merged, gone: gone, stale: seconds > 0 && input.now - seconds > staleDays * day,
      localOnly: local && !merged && (upstream.isEmpty || gone),
      protectedReason: protectedReason(name: shortName, current: current, otherWorktree: local && !current && !worktree.isEmpty, baseName: input.baseName)))
  }
  return branches
}

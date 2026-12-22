import Foundation

public struct PullRequestGroup: Equatable, Sendable {
  public var title: String
  public var number: Int?
  public var merge: CommitWithBody
  public var commits: [CommitWithBody]
}

public struct PullRequestSplit: Equatable, Sendable {
  public var groups: [PullRequestGroup]
  // Commits that came in outside any merge, such as direct pushes or squash merges.
  public var other: [CommitWithBody]
}

private func isMerge(_ commit: CommitWithBody) -> Bool { commit.record.parents.count > 1 }

// A GitHub merge commit carries the pull request title in its body; the branch name is the fallback.
func mergeTitle(_ commit: CommitWithBody) -> (title: String, number: Int?) {
  let subject = commit.record.subject
  if let github = subject.firstMatch(of: #/^Merge pull request #(\d+) from [^\/\s]+\/(.+)$/#) {
    var first = (commit.body.components(separatedBy: "\n").first ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
    if first.hasSuffix(".") { first.removeLast() }
    return (first.isEmpty ? String(github.2) : first, Int(github.1))
  }
  if let branch = subject.firstMatch(of: #/^Merge (?:remote-tracking )?branch '([^']+)'/#) { return (String(branch.1), nil) }
  return (subject, nil)
}

// The commits of the range that can be reached from `start`, following parents.
private func reach(_ start: String, _ byHash: [String: CommitWithBody]) -> Set<String> {
  var seen = Set<String>()
  var stack = [start]
  while let hash = stack.popLast() {
    guard let commit = byHash[hash], !seen.contains(hash) else { continue }
    seen.insert(hash)
    stack += commit.record.parents
  }
  return seen
}

// A merge owns what its later parents bring in on top of its first parent. The newest merge claims a commit first,
// and merges that happen inside a pull request (such as main merged into the branch) are not headings of their own.
public func splitByPullRequest(_ commits: [CommitWithBody]) -> PullRequestSplit {
  let byHash = Dictionary(commits.map { ($0.record.hash, $0) }, uniquingKeysWith: { _, last in last })
  var claimed = Set<String>()
  var groups: [PullRequestGroup] = []
  for merge in commits.filter(isMerge) where !claimed.contains(merge.record.hash) {
    let parents = merge.record.parents
    let onMainLine = reach(parents[0], byHash)
    let owned = Set(parents.dropFirst().flatMap { reach($0, byHash) }.filter { !onMainLine.contains($0) && !claimed.contains($0) })
    claimed.formUnion(owned)
    claimed.insert(merge.record.hash)
    let members = commits.filter { owned.contains($0.record.hash) && !isMerge($0) }
    if !members.isEmpty {
      let heading = mergeTitle(merge)
      groups.append(PullRequestGroup(title: heading.title, number: heading.number, merge: merge, commits: members))
    }
  }
  return PullRequestSplit(groups: groups, other: commits.filter { !claimed.contains($0.record.hash) && !isMerge($0) })
}

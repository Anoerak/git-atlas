import Foundation

private let fallbackBases = ["main", "master", "develop", "trunk"]

// The commit a ref points to; nil when there is no such ref.
private func commitOf(_ git: GitRunner, _ ref: String) async -> String? {
  let hash = (await git.probe(["rev-parse", "--verify", "-q", "\(ref)^{commit}"]))?.trimmingCharacters(in: .whitespacesAndNewlines)
  return hash?.isEmpty == false ? hash : nil
}

// The branch the others are compared with: the one the person chose, then the remote's default branch, then a branch with a common name.
func detectBase(_ git: GitRunner, wanted: String?, remotes: [String]) async -> String? {
  let ordered = remotes.sorted { ($0 == "origin" ? 1 : 0) > ($1 == "origin" ? 1 : 0) }
  if let wanted, await commitOf(git, wanted) != nil { return wanted }
  for remote in ordered {
    let head = (await git.probe(["symbolic-ref", "-q", "--short", "refs/remotes/\(remote)/HEAD"]))?.trimmingCharacters(in: .whitespacesAndNewlines)
    if let head, !head.isEmpty, await commitOf(git, head) != nil { return head }
  }
  for name in fallbackBases {
    for remote in ordered where await commitOf(git, "refs/remotes/\(remote)/\(name)") != nil { return "\(remote)/\(name)" }
    if await commitOf(git, "refs/heads/\(name)") != nil { return name }
  }
  return nil
}

public func readHealth(_ git: GitRunner, wantedBase: String? = nil, now: Date = Date()) async throws -> HealthData {
  let remotes = await listRemotes(git)
  let base = await detectBase(git, wanted: wantedBase, remotes: remotes)
  // The hash goes into the format string, so a ref name with odd characters cannot break it.
  let tip = base == nil ? nil : await commitOf(git, base!)
  async let text = git.run(["for-each-ref", "--format=\(healthFormat)", "refs/heads", "refs/remotes"])
  async let mergedText = tip == nil ? nil : await git.probe(["for-each-ref", "--merged=\(tip!)", "--format=%(refname)", "refs/heads", "refs/remotes"])
  // Needs git 2.41; without it the dialog shows no counts.
  async let countsText = tip == nil ? nil : await git.probe(["for-each-ref", "--format=\(countsFormat(tip!))", "refs/heads", "refs/remotes"])
  let mergedLines = (await mergedText ?? "").components(separatedBy: "\n").filter { !$0.isEmpty }
  let counts = await countsText
  let input = HealthInput(remoteNames: remotes, merged: Set(mergedLines), counts: counts == nil ? nil : parseCounts(counts!),
                          baseName: baseName(of: base, remoteNames: remotes), now: Int(now.timeIntervalSince1970))
  return HealthData(base: base, branches: parseHealth(try await text, input))
}

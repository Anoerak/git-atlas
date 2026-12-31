import Foundation

private let infoFormat = "%H%x1f%an%x1f%at%x1f%s"
private let firstParentLimit = 20_000
private let reachedLimit = 3

private func lines(_ text: String?) -> [String] { (text ?? "").components(separatedBy: "\n").filter { !$0.isEmpty } }

private func parseInfo(_ line: String) -> WhereCommit? {
  let parts = line.components(separatedBy: "\u{1f}")
  guard let hash = parts.first, !hash.isEmpty else { return nil }
  return WhereCommit(hash: hash, subject: parts.count > 3 ? parts[3...].joined(separator: "\u{1f}") : "", author: parts.count > 1 ? parts[1] : "", time: parts.count > 2 ? Int(parts[2]) ?? 0 : 0)
}

private func infoOf(_ git: GitRunner, _ hash: String) async throws -> WhereCommit {
  let text = (await git.probe(["show", "-s", "--format=\(infoFormat)", hash, "--"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
  guard let info = parseInfo(text) else { throw GitError(args: ["show", hash], stderr: String(localized: "Commit \(hash) was not found.", bundle: .module), stdout: "", code: 1) }
  return info
}

private func isAncestor(_ git: GitRunner, _ hash: String, of rev: String) async -> Bool {
  await git.probe(["merge-base", "--is-ancestor", hash, rev]) != nil
}

// The commit on the first-parent line of `tip` where `hash` came in: the oldest one that can reach it. Nil when the tip does not contain it,
// or when the line is longer than the scan and the entry point is further back.
private func entryOn(_ git: GitRunner, _ hash: String, tip: String) async -> String? {
  let line = lines(await git.probe(["rev-list", "--first-parent", "--max-count=\(firstParentLimit)", tip, "--"]))
  guard let newest = line.first, await isAncestor(git, hash, of: newest) else { return nil }
  var low = 0
  var high = line.count - 1
  while low < high {
    let middle = (low + high + 1) / 2
    if await isAncestor(git, hash, of: line[middle]) { low = middle } else { high = middle - 1 }
  }
  return low == line.count - 1 && line.count == firstParentLimit ? nil : line[low]
}

// `git name-rev` answers "main~3" or "fix/x^2": the branch is what comes before the first step back, and a second-parent hop means no branch of its own.
func branchOfRev(_ name: String) -> String? {
  let text = name.trimmingCharacters(in: .whitespacesAndNewlines)
  if text.isEmpty || text == "undefined" || text.contains("^") { return nil }
  let branch = text.components(separatedBy: "~")[0]
  if branch.isEmpty { return nil }
  for prefix in ["heads/", "remotes/"] where branch.hasPrefix(prefix) { return String(branch.dropFirst(prefix.count)) }
  return branch
}

private func writtenOn(_ git: GitRunner, _ hash: String) async -> String? {
  for pattern in ["refs/heads/*", "refs/remotes/*"] {
    if let name = branchOfRev(await git.probe(["name-rev", "--name-only", "--no-undefined", "--refs=\(pattern)", hash]) ?? "") { return name }
  }
  return nil
}

private func tagsOf(_ git: GitRunner, _ args: [String]) async -> [WhereTag] {
  let text = await git.probe(["for-each-ref"] + args + ["--format=%(refname:short)%1f%(creatordate:unix)", "refs/tags"])
  return lines(text).map { line in
    let parts = line.components(separatedBy: "\u{1f}")
    return WhereTag(name: parts[0], time: parts.count > 1 ? Int(parts[1]) ?? 0 : 0)
  }
}

// Every branch and remote branch as the graph names it. Full ref names, so a remote's HEAD (which git 2.4x+ shortens to just "origin") is dropped.
private func branchNames(_ git: GitRunner) async -> [String] {
  lines(await git.probe(["for-each-ref", "--format=%(refname)", "refs/heads", "refs/remotes"])).compactMap { ref in
    if ref.hasPrefix("refs/heads/") { return String(ref.dropFirst("refs/heads/".count)) }
    if ref.hasPrefix("refs/remotes/"), !ref.hasSuffix("/HEAD") { return String(ref.dropFirst("refs/remotes/".count)) }
    return nil
  }
}

private func afterSlash(_ name: String) -> String {
  guard let slash = name.firstIndex(of: "/") else { return name }
  return String(name[name.index(after: slash)...])
}

// Where a commit went: who has it, how it got into the main branch and the others, and the first tag that carries it.
public func readWhere(_ git: GitRunner, hash: String, now: Date = Date()) async throws -> WhereData {
  let commit = try await infoOf(git, hash)
  let remotes = await listRemotes(git)
  // The main branch as you have it: the local branch of that name when there is one, else the remote's.
  let detected = await detectBase(git, wanted: nil, remotes: remotes)
  let localName = detected.flatMap { baseName(of: $0, remoteNames: remotes) }
  var base = detected
  if let localName, await git.probe(["rev-parse", "--verify", "-q", "refs/heads/\(localName)"]) != nil { base = localName }
  async let containsText = git.probe(["for-each-ref", "--contains", commit.hash, "--format=%(refname)", "refs/heads", "refs/remotes", "refs/tags"])
  async let all = branchNames(git)
  async let written = writtenOn(git, commit.hash)
  async let tags = tagsOf(git, ["--contains", commit.hash, "--sort=creatordate"])
  async let latest = tagsOf(git, ["--sort=-creatordate", "--count=1"])
  let contains = parseContaining(await containsText ?? "")
  let have = contains.branches + contains.remotes
  let missing = (await all).filter { !have.contains($0) }
  let inBase = base.map(have.contains) ?? false
  let entry = inBase ? await entryOn(git, commit.hash, tip: base!) : nil
  let merge = entry != nil && entry != commit.hash ? try await infoOf(git, entry!) : nil
  let writtenBranch = await written
  let skip = Set([base, base.flatMap { baseName(of: $0, remoteNames: remotes) }, writtenBranch].compactMap { $0 })
  let others =
    contains.branches.filter { !skip.contains($0) }
    + contains.remotes.filter { !skip.contains($0) && !contains.branches.contains(afterSlash($0)) }
  var reached: [WhereReach] = []
  for branch in others.prefix(reachedLimit) {
    if let via = await entryOn(git, commit.hash, tip: branch), via != commit.hash { reached.append(WhereReach(branch: branch, via: try await infoOf(git, via))) }
  }
  let facts = WhereFacts(
    commit: commit, base: base, inBase: inBase, direct: entry == commit.hash, writtenOn: writtenBranch, merge: merge, reached: reached,
    have: have, missing: missing, tags: await tags, latestTag: await latest.first)
  return buildWhere(facts, now: Int(now.timeIntervalSince1970))
}

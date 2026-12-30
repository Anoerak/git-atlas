import Foundation

public func readRefs(_ git: GitRunner) async throws -> RefsData {
  async let refsText = git.run(["for-each-ref", "--format=\(refsFormat)", "refs/heads", "refs/remotes", "refs/tags"])
  async let remotesText = git.probe(["remote"])
  async let stashText = git.probe(["stash", "list", "--format=\(stashFormat)"])
  async let headName = git.probe(["symbolic-ref", "--short", "-q", "HEAD"])
  async let headHash = git.probe(["rev-parse", "--verify", "-q", "HEAD"])

  let remoteNames = (await remotesText ?? "").components(separatedBy: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
  // "Merged" means merged into the main branch, as in Branch Health, not into the branch checked out.
  let base = await detectBase(git, wanted: nil, remotes: remoteNames)
  var tip: String?
  if let base { tip = await commitOf(git, base) }
  var merged: Set<String> = []
  if let tip { merged = Set((await git.probe(["for-each-ref", "--merged=\(tip)", "--format=%(refname)", "refs/heads"]) ?? "").components(separatedBy: "\n")) }
  let mainName = baseName(of: base, remoteNames: remoteNames)
  let all = parseRefs(try await refsText, remoteNames: remoteNames).map { ref -> RefRecord in
    // A branch at the commit of the main branch has nothing merged yet (it may have just been made), and a main branch is not
    // merged into itself.
    guard ref.kind == .branch, !ref.current, merged.contains(ref.fullName), ref.hash != tip, !isMainName(ref.name, baseName: mainName) else { return ref }
    var next = ref
    next.merged = true
    return next
  }
  func clean(_ text: String?) -> String? {
    let trimmed = text?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
    return trimmed.isEmpty ? nil : trimmed
  }
  return RefsData(
    branches: all.filter { $0.kind == .branch },
    remotes: all.filter { $0.kind == .remote },
    remoteNames: remoteNames,
    tags: all.filter { $0.kind == .tag },
    stashes: parseStashes(await stashText ?? ""),
    head: HeadInfo(name: clean(await headName), hash: clean(await headHash)),
    mergedBase: tip == nil ? nil : base
  )
}

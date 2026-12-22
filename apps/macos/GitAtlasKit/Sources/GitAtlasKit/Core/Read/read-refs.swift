import Foundation

public func readRefs(_ git: GitRunner) async throws -> RefsData {
  async let refsText = git.run(["for-each-ref", "--format=\(refsFormat)", "refs/heads", "refs/remotes", "refs/tags"])
  async let remotesText = git.probe(["remote"])
  async let stashText = git.probe(["stash", "list", "--format=\(stashFormat)"])
  async let headName = git.probe(["symbolic-ref", "--short", "-q", "HEAD"])
  async let headHash = git.probe(["rev-parse", "--verify", "-q", "HEAD"])
  async let mergedText = git.probe(["for-each-ref", "--merged=HEAD", "--format=%(refname)", "refs/heads"])

  let remoteNames = (await remotesText ?? "").components(separatedBy: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
  let merged = Set((await mergedText ?? "").components(separatedBy: "\n").filter { !$0.isEmpty })
  let all = parseRefs(try await refsText, remoteNames: remoteNames).map { ref -> RefRecord in
    guard ref.kind == .branch, !ref.current, merged.contains(ref.fullName) else { return ref }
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
    head: HeadInfo(name: clean(await headName), hash: clean(await headHash))
  )
}

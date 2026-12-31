import Foundation

// Taking files out of every commit of every branch and tag. Nothing is written until the plan is applied, and nothing is sent
// until it is pushed.

struct RefMove: Sendable {
  let ref: String
  let old: String
  let new: String
}

public struct RemovalPlan: Sendable {
  public let paths: [String]
  // Commits that have one of the files, and commits that get a new id.
  public let holding: Int
  public let rewritten: Int
  // Of those, the ones that lose a signature.
  public let unsigned: Int
  public let branches: [String]
  public let tags: [String]
  // "origin/main": what only a force push changes.
  public let remoteBranches: [String]
  // Refs that are left alone and would still hold the old commits.
  public let others: [String]
  // Other paths with the same content.
  public let twins: [String]
  let blobs: [String]
  let hash: ObjectHash
  let objects: [NewObject]
  let moves: [RefMove]
}

public struct PendingRemoval: Equatable, Sendable {
  public let remoteBranches: [String]
  public let tags: [String]
  public var isEmpty: Bool { remoteBranches.isEmpty && tags.isEmpty }
}

private let pending = "refs/gitatlas/pending"
private let offline = ["GIT_NO_LAZY_FETCH": "1", "GIT_NO_REPLACE_OBJECTS": "1"]
private let everything = ["--branches", "--tags", "--remotes", "HEAD"]

private func lines(_ text: String) -> [String] { text.split(separator: "\n").map(String.init) }

private func refused(_ message: String) -> ActionRefused { ActionRefused(message: message) }

private func unfinished(_ git: GitRunner) async throws -> Bool {
  try await !git.run(["for-each-ref", "--count=1", pending]).isEmpty
}

private func hasStash(_ git: GitRunner) async -> Bool {
  await git.probe(["rev-parse", "-q", "--verify", "refs/stash"]) != nil
}

private func hasOtherWorktrees(_ git: GitRunner) async throws -> Bool {
  try await lines(git.run(["worktree", "list", "--porcelain"])).filter { $0.hasPrefix("worktree ") }.count > 1
}

// Why the history cannot be rewritten as things are; nil when it can.
public func removalBlocker(_ git: GitRunner) async throws -> String? {
  let facts = try await lines(git.run(["rev-parse", "--is-bare-repository", "--is-shallow-repository"]))
  if facts.first == "true" { return String(localized: "This needs a repository with a working folder.", bundle: .module) }
  if facts.last == "true" { return String(localized: "This clone is shallow and does not hold all of the history. Fetch the rest first.", bundle: .module) }
  if try await unfinished(git) { return String(localized: "Finish the previous removal first.", bundle: .module) }
  if await git.probe(["symbolic-ref", "-q", "HEAD"]) == nil { return String(localized: "Check out a branch first.", bundle: .module) }
  if try await hasOtherWorktrees(git) { return String(localized: "Remove the other worktrees first: they would keep the old commits.", bundle: .module) }
  if await hasStash(git) { return String(localized: "Apply or drop the stashes first: they would keep the old commits.", bundle: .module) }
  let bisecting = await absoluteGitDir(git).map { FileManager.default.fileExists(atPath: "\($0)/BISECT_LOG") } ?? false
  if await readOperation(git) != nil || bisecting { return String(localized: "Finish or abort the operation in progress first.", bundle: .module) }
  if try await !git.run(["status", "--porcelain", "--untracked-files=no"]).isEmpty { return String(localized: "Commit or discard your changes first.", bundle: .module) }
  if try await !git.run(["for-each-ref", "--count=1", "refs/replace"]).isEmpty { return String(localized: "This repository has replace refs, which cannot be rewritten.", bundle: .module) }
  return nil
}

private final class Gathered: @unchecked Sendable {
  private let lock = NSLock()
  private var all: Set<String> = []
  func add(_ item: String) { lock.withLock { _ = all.insert(item) } }
  var sorted: [String] { lock.withLock { all.sorted() } }
}

// Every path the history has a file at.
public func historyPaths(_ git: GitRunner) async throws -> [String] {
  let found = Gathered()
  let args = ["-c", "core.quotepath=false", "log"] + everything + ["--root", "--no-renames", "--name-only", "--diff-merges=first-parent", "--format=", "--"]
  try await git.eachLine(args, env: offline) { line in
    if !line.isEmpty { found.add(unquotedPath(String(decoding: line, as: UTF8.self))) }
  }
  return found.sorted
}

// The paths, other than these, that have had one of the contents.
private func paths(of blobs: Set<String>, besides: Set<String>, _ git: GitRunner) async throws -> [String] {
  let found = Gathered()
  let args = ["-c", "core.quotepath=false", "log"] + everything + ["--root", "--no-renames", "--raw", "--no-abbrev", "--diff-merges=first-parent", "--format=", "--"]
  try await git.eachLine(args, env: offline) { line in
    guard line.first == UInt8(ascii: ":") else { return }
    let text = String(decoding: line, as: UTF8.self)
    let parts = text.split(separator: "\t", maxSplits: 1)
    let fields = parts.first?.split(separator: " ") ?? []
    guard parts.count == 2, fields.count > 3, blobs.contains(String(fields[3])) else { return }
    let path = unquotedPath(String(parts[1]))
    if !besides.contains(path) { found.add(path) }
  }
  return found.sorted
}

// Reads objects in one go, keeping their exact bytes.
private func objects(_ ids: [String], _ git: GitRunner) async throws -> [String: [UInt8]] {
  if ids.isEmpty { return [:] }
  let output = [UInt8](try await git.data(["cat-file", "--batch"], input: Data((ids.joined(separator: "\n") + "\n").utf8), env: offline))
  var found: [String: [UInt8]] = [:]
  var at = 0
  for id in ids {
    guard at < output.count, let end = output[at...].firstIndex(of: 10) else { break }
    let header = String(decoding: output[at..<end], as: UTF8.self).split(separator: " ")
    guard header.count == 3, let size = Int(header[2]), end + 1 + size <= output.count else { break }
    found[id] = Array(output[(end + 1)..<(end + 1 + size)])
    at = end + 2 + size
  }
  guard found.count == Set(ids).count else {
    throw refused(String(localized: "Not all of the history is on this Mac, so it cannot be rewritten.", bundle: .module))
  }
  return found
}

private struct Ref {
  let name: String
  let id: String
  let type: String
}

public func planRemoval(_ git: GitRunner, paths wanted: [String]) async throws -> RemovalPlan {
  if let reason = try await removalBlocker(git) { throw refused(reason) }
  let format = try await git.run(["rev-parse", "--show-object-format"]).trimmingCharacters(in: .whitespacesAndNewlines)
  guard let hash = ObjectHash(rawValue: format) else { throw refused(String(localized: "This repository uses a hash that is not known here.", bundle: .module)) }
  let listing = try await git.run(["for-each-ref", "--format=%(refname)%09%(objectname)%09%(objecttype)%09%(symref)", "refs/heads", "refs/tags", "refs/remotes"])
  let refs = lines(listing).compactMap { line -> Ref? in
    let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
    return fields.count == 4 && fields[3].isEmpty ? Ref(name: fields[0], id: fields[1], type: fields[2]) : nil
  }

  // Annotated tags, followed through any tags of tags down to what they name.
  var tagObjects: [String: [UInt8]] = [:]
  var tips = refs.filter { $0.type == "commit" }.map(\.id)
  var level = refs.filter { $0.type == "tag" }.map(\.id)
  while !level.isEmpty {
    let read = try await objects(level, git)
    tagObjects.merge(read) { $1 }
    var next: [String] = []
    for content in read.values {
      guard let tag = readTag(content) else { continue }
      if tag.type == "commit" { tips.append(tag.object) }
      if tag.type == "tag", tagObjects[tag.object] == nil { next.append(tag.object) }
    }
    level = next
  }

  let order = try await lines(git.run(["rev-list", "--topo-order", "--reverse", "--stdin"], stdin: tips.joined(separator: "\n") + "\n", timeout: 0, env: offline))
  let commits = try await objects(order, git)
  var heads: [String: CommitHead] = [:]
  for (id, content) in commits { heads[id] = readCommit(content) }

  // The trees along the paths, a level of folders at a time.
  let remove = PathTree(wanted)
  var trees: [String: [UInt8]] = [:]
  var walk = Set(heads.values.map(\.tree)).map { ($0, remove) }
  while !walk.isEmpty {
    try Task.checkCancellation()
    let missing = Array(Set(walk.map(\.0).filter { trees[$0] == nil }))
    trees.merge(try await objects(missing, git)) { $1 }
    var next: [(String, PathTree)] = []
    var seen: Set<String> = []
    for (id, node) in walk {
      for entry in treeEntries(trees[id] ?? [], idSize: hash.size) ?? [] where entry.isFolder {
        if let below = node.folders[entry.name], seen.insert("\(entry.id) \(below.prefix)").inserted { next.append((entry.id, below)) }
      }
    }
    walk = next
  }

  var pruner = TreePruner(hash: hash, trees: trees)
  let emptyTree = hash.id("tree", [])
  var made: [NewObject] = []
  var new: [String: String] = [:]
  var roots: [String] = []
  var (holding, unsigned, emptied) = (0, 0, false)
  for id in order {
    try Task.checkCancellation()
    guard let head = heads[id], let content = commits[id] else { continue }
    let pruned = try pruner.prune(head.tree, remove)
    let tree = pruned ?? emptyTree
    if pruned == nil { emptied = true }
    let parents = head.parents.map { new[$0] ?? $0 }
    guard tree != head.tree || parents != head.parents else { continue }
    if tree != head.tree { holding += 1 }
    if parents == head.parents { roots.append(id) }
    if head.signed { unsigned += 1 }
    let rewritten = rewrittenCommit(content, tree: tree, parents: parents)
    let newID = hash.id("commit", rewritten)
    new[id] = newID
    made.append(NewObject(type: "commit", id: newID, content: rewritten))
  }
  guard holding > 0 else { throw refused(String(localized: "No commit of a branch or tag holds that file.", bundle: .module)) }

  var tagMoves: [String: String] = [:]
  func moved(_ id: String) -> String {
    if let known = tagMoves[id] { return known }
    guard let content = tagObjects[id], let tag = readTag(content) else { return id }
    let target = tag.type == "commit" ? new[tag.object] ?? tag.object : tag.type == "tag" ? moved(tag.object) : tag.object
    var result = id
    if target != tag.object {
      let retargeted = retargetedTag(content, object: target)
      result = hash.id("tag", retargeted)
      made.append(NewObject(type: "tag", id: result, content: retargeted))
    }
    tagMoves[id] = result
    return result
  }
  let moves = refs.compactMap { ref -> RefMove? in
    let now = ref.type == "tag" ? moved(ref.id) : new[ref.id] ?? ref.id
    return now == ref.id ? nil : RefMove(ref: ref.name, old: ref.id, new: now)
  }
  let allTrees = pruner.made.map { NewObject(type: "tree", id: $0.key, content: $0.value) } + (emptied ? [NewObject(type: "tree", id: emptyTree, content: [])] : [])

  var others: [String] = []
  if !roots.isEmpty {
    // Every rewritten commit descends from one of these.
    let containing = try await lines(git.run(["for-each-ref", "--format=%(refname)"] + roots.prefix(200).flatMap { ["--contains", $0] }, timeout: 0))
    others = containing.filter { name in !["refs/heads/", "refs/tags/", "refs/remotes/"].contains { name.hasPrefix($0) } }
  }
  let contents = pruner.removed.subtracting([hash.id("blob", [])])
  let twins = contents.isEmpty ? [] : try await paths(of: contents, besides: Set(wanted), git)

  func names(_ prefix: String) -> [String] { moves.filter { $0.ref.hasPrefix(prefix) }.map { String($0.ref.dropFirst(prefix.count)) } }
  return RemovalPlan(
    paths: wanted, holding: holding, rewritten: new.count, unsigned: unsigned, branches: names("refs/heads/"), tags: names("refs/tags/"),
    remoteBranches: names("refs/remotes/"), others: others, twins: twins, blobs: contents.sorted(), hash: hash, objects: allTrees + made, moves: moves)
}

private func write(_ plan: RemovalPlan, _ git: GitRunner) async throws {
  _ = try await git.data(["index-pack", "--stdin"], input: try packed(plan.objects, hash: plan.hash))
  let asked = plan.objects.map(\.id).joined(separator: "\n") + "\n"
  let answer = try await git.data(["cat-file", "--batch-check"], input: Data(asked.utf8), env: offline)
  guard !lines(String(decoding: answer, as: UTF8.self)).contains(where: { $0.hasSuffix(" missing") }) else {
    throw refused(String(localized: "Git wrote other objects than expected, so nothing was changed.", bundle: .module))
  }
}

// "refs/remotes/team/origin/main" is the branch "main" of "team/origin": the longest remote name wins.
private func split(_ branch: String, _ remotes: [String]) -> (remote: String, branch: String)? {
  guard let remote = remotes.sorted(by: { $0.count > $1.count }).first(where: { branch.hasPrefix("\($0)/") }) else { return nil }
  return (remote, String(branch.dropFirst(remote.count + 1)))
}

// `backup` is where to put a bundle of everything as it was. It still holds the files.
public func applyRemoval(_ git: GitRunner, _ plan: RemovalPlan, backup: String? = nil) async throws {
  if let reason = try await removalBlocker(git) { throw refused(reason) }
  let head = try await git.run(["symbolic-ref", "-q", "HEAD"]).trimmingCharacters(in: .whitespacesAndNewlines)
  if let backup {
    let top = try await git.run(["rev-parse", "--show-toplevel"]).trimmingCharacters(in: .whitespacesAndNewlines)
    let folder = URL(fileURLWithPath: backup).deletingLastPathComponent().resolvingSymlinksInPath().path
    if (folder + "/").hasPrefix(URL(fileURLWithPath: top).resolvingSymlinksInPath().path + "/") {
      throw refused(String(localized: "Keep the backup outside the repository, so it cannot be committed.", bundle: .module))
    }
    _ = try await git.run(["bundle", "create", backup, "--all"], timeout: 0)
    _ = try await git.run(["bundle", "verify", "-q", backup], timeout: 0)
  }
  try await write(plan, git)

  let remotes = await listRemotes(git)
  var updates: [String] = []
  for move in plan.moves {
    if move.ref.hasPrefix("refs/remotes/") {
      guard let at = split(String(move.ref.dropFirst("refs/remotes/".count)), remotes) else { continue }
      updates.append("create \(pending)/new/\(at.remote)/heads/\(at.branch) \(move.new)")
      updates.append("create \(pending)/old/\(at.remote)/heads/\(at.branch) \(move.old)")
    } else {
      updates.append("update \(move.ref) \(move.new) \(move.old)")
      if move.ref.hasPrefix("refs/tags/"), !remotes.isEmpty {
        let tag = move.ref.dropFirst("refs/tags/".count)
        updates.append("create \(pending)/new/tags/\(tag) \(move.new)")
        updates.append("create \(pending)/old/tags/\(tag) \(move.old)")
      }
    }
  }
  // One transaction: a ref that moved since the plan was made stops all of it.
  _ = try await git.run(["update-ref", "-m", "remove a file from history", "--stdin"], stdin: updates.joined(separator: "\n") + "\n", timeout: 0)
  // The index follows the branch. The files in the folder are not touched, so the removed one stays there, untracked.
  if plan.moves.contains(where: { $0.ref == head }) { _ = try await git.run(["reset", "-q"], timeout: 0) }
}

private struct Waiting {
  var branches: [(remote: String, branch: String, new: String, old: String)] = []
  var tags: [(name: String, new: String, old: String)] = []
}

private func waiting(_ git: GitRunner) async throws -> Waiting {
  let listing = try await git.run(["for-each-ref", "--format=%(refname) %(objectname)", pending])
  var found: [String: String] = [:]
  for line in lines(listing) {
    let fields = line.split(separator: " ").map(String.init)
    if fields.count == 2 { found[String(fields[0].dropFirst(pending.count + 1))] = fields[1] }
  }
  var result = Waiting()
  for (name, new) in found.sorted(by: { $0.key < $1.key }) where name.hasPrefix("new/") {
    let rest = String(name.dropFirst("new/".count))
    guard let old = found["old/\(rest)"] else { continue }
    if rest.hasPrefix("tags/") {
      result.tags.append((String(rest.dropFirst("tags/".count)), new, old))
    } else if let at = rest.range(of: "/heads/") {
      result.branches.append((String(rest[..<at.lowerBound]), String(rest[at.upperBound...]), new, old))
    }
  }
  return result
}

// What a force push still has to replace.
public func pendingRemoval(_ git: GitRunner) async throws -> PendingRemoval {
  let left = try await waiting(git)
  return PendingRemoval(remoteBranches: left.branches.map { "\($0.remote)/\($0.branch)" }, tags: left.tags.map(\.name))
}

private func forget(_ names: [String], _ git: GitRunner) async throws {
  if names.isEmpty { return }
  let updates = names.flatMap { ["delete \(pending)/new/\($0)", "delete \(pending)/old/\($0)"] }
  _ = try await git.run(["update-ref", "--stdin"], stdin: updates.joined(separator: "\n") + "\n")
}

public func discardPendingRemoval(_ git: GitRunner) async throws {
  let left = try await waiting(git)
  try await forget(left.branches.map { "\($0.remote)/heads/\($0.branch)" } + left.tags.map { "tags/\($0.name)" }, git)
}

// Replaces on each remote exactly what it had, with the same commits without the files. Commits that were never pushed stay
// unpushed. A branch that someone else has pushed to since is refused, and then nothing of that remote changes. Returns the
// tags a remote has at something else, which are left alone: "origin/v1".
public func pushRemoval(_ git: GitRunner) async throws -> [String] {
  let left = try await waiting(git)
  let quiet = ["GIT_TERMINAL_PROMPT": "0"]
  var others: [String] = []
  for remote in await listRemotes(git) {
    let branches = left.branches.filter { $0.remote == remote }
    var theirs: [String: String] = [:]
    if !left.tags.isEmpty {
      for line in try await lines(git.run(["ls-remote", "--tags", "--refs", remote], timeout: 0, env: quiet)) {
        let fields = line.split(separator: "\t").map(String.init)
        if fields.count == 2 { theirs[String(fields[1].dropFirst("refs/tags/".count))] = fields[0] }
      }
    }
    let tags = left.tags.filter { theirs[$0.name] == $0.old }
    others += left.tags.filter { theirs[$0.name] != nil && theirs[$0.name] != $0.old && theirs[$0.name] != $0.new }.map { "\(remote)/\($0.name)" }
    let refs = branches.map { (ref: "refs/heads/\($0.branch)", new: $0.new, old: $0.old) } + tags.map { (ref: "refs/tags/\($0.name)", new: $0.new, old: $0.old) }
    if refs.isEmpty { continue }
    let leases = refs.map { "--force-with-lease=\($0.ref):\($0.old)" }
    _ = try await git.run(["push", "--atomic", "--no-follow-tags"] + leases + [remote] + refs.map { "\($0.new):\($0.ref)" }, timeout: 0, env: quiet)
    try await forget(branches.map { "\(remote)/heads/\($0.branch)" }, git)
  }
  try await forget(left.tags.map { "tags/\($0.name)" }, git)
  return others
}

// Deletes the old commits from this repository, with all of its undo history. Returns where the removed content still is,
// which is empty when it is gone.
public func purgeRemoved(_ git: GitRunner, _ plan: RemovalPlan?) async throws -> [String] {
  if try await unfinished(git) { throw refused(String(localized: "Push first, or give up the push.", bundle: .module)) }
  if await hasStash(git) { throw refused(String(localized: "Apply or drop the stashes first: they would keep the old commits.", bundle: .module)) }
  if try await hasOtherWorktrees(git) { throw refused(String(localized: "Remove the other worktrees first: they would keep the old commits.", bundle: .module)) }
  _ = await git.probe(["update-ref", "-d", "ORIG_HEAD"])
  _ = try await git.run(["reflog", "expire", "--expire=now", "--expire-unreachable=now", "--all"], timeout: 0)
  _ = try await git.run(["gc", "--prune=now", "--quiet"], timeout: 0)
  guard let plan, !plan.blobs.isEmpty else { return [] }
  let answer = try await git.data(["cat-file", "--batch-check"], input: Data((plan.blobs.joined(separator: "\n") + "\n").utf8), env: offline)
  let still = lines(String(decoding: answer, as: UTF8.self)).filter { !$0.hasSuffix(" missing") }.compactMap { $0.split(separator: " ").first.map(String.init) }
  if still.isEmpty { return [] }
  let found = try await paths(of: Set(still), besides: [], git) + plan.others
  return found.isEmpty ? [String(localized: "something git still keeps", bundle: .module)] : found
}

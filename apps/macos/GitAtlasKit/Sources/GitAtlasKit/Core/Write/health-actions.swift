import Foundation

private let listed = 8
private let maxReported = 3

private func bullets(_ names: [String]) -> [String] {
  let lines = names.prefix(listed).map { "- \($0)" }
  return names.count > listed ? lines + ["- \(andMoreText(names.count - listed))"] : lines
}

// What to ask before deleting: a plain question when everything is merged, a stronger one when commits would be left behind.
public func deleteConfirmation(_ items: [DeleteItem], base: String?) -> Confirmation {
  let remotes = items.compactMap(\.remote).reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
  let unmerged = items.filter(\.unmerged)
  var lines = bullets(items.map(\.name)) + [""]
  if unmerged.isEmpty {
    lines.append(base.map { String(localized: "Their commits are all in \($0).", bundle: .module) } ?? String(localized: "Their commits are all in the main branch.", bundle: .module))
  } else {
    let main = base ?? String(localized: "the main branch", bundle: .module)
    lines.append(String(localized: "\(unmerged.count) branches have commits that \(main) does not have:", bundle: .module))
    lines += bullets(unmerged.map(\.name))
    lines.append("")
    lines.append(remotes.isEmpty ? String(localized: "The commits stay in the reflog for a while, and `git branch <name> <hash>` brings a branch back.", bundle: .module)
                 : String(localized: "Those commits may be lost, because nothing else points to them.", bundle: .module))
  }
  if !remotes.isEmpty { lines += ["", String(localized: "This removes the branches on the remote for everyone.", bundle: .module)] }
  let question = remotes.isEmpty ? String(localized: "Delete \(items.count) branches?", bundle: .module)
    : remotes.count == 1 ? String(localized: "Delete \(items.count) branches from \(remotes[0])?", bundle: .module) : String(localized: "Delete \(items.count) branches from the remotes?", bundle: .module)
  return Confirmation(question: question, action: unmerged.isEmpty ? String(localized: "Delete", bundle: .module) : String(localized: "Delete anyway", bundle: .module), detail: lines.joined(separator: "\n"), destructive: true)
}

public struct BulkDeletion: Equatable, Sendable {
  public var deleted: [DeleteItem]
  public var skipped: [String]
  public var message: String
  public var ok: Bool { skipped.isEmpty }
}

// The reason a branch is left alone, or nil when it can go.
private func refusal(_ item: DeleteItem, current: String?, baseName: String?, remoteNames: [String]) -> String? {
  let branch = item.remote.map { String(item.name.dropFirst($0.count + 1)) } ?? item.name
  if let reason = protectedReason(name: branch, current: item.remote == nil && branch == current, otherWorktree: false, baseName: baseName) { return reason.lowercased() }
  if let remote = item.remote, !remoteNames.isEmpty, !remoteNames.contains(remote) { return String(localized: "that remote no longer exists", bundle: .module) }
  return nil
}

// Why nothing can be deleted, or nil when every ticked branch may go; checked before the question is asked.
public func deletionBlocked(_ git: GitRunner, _ items: [DeleteItem], base: String?) async -> String? {
  if items.isEmpty { return String(localized: "No branches are selected.", bundle: .module) }
  async let current = currentBranch(git)
  async let remotes = listRemotes(git)
  let (now, names) = (await current, await remotes)
  let baseName = baseName(of: base, remoteNames: names)
  let blocked = items.compactMap { item in refusal(item, current: now, baseName: baseName, remoteNames: names).map { "\(item.name): \($0)" } }
  return blocked.isEmpty ? nil : String(localized: "Nothing was deleted. \(blocked.prefix(maxReported).joined(separator: "; ")).", bundle: .module)
}

// The branch must still be where the dialog saw it, so commits made since are never deleted unseen.
private func unchanged(_ git: GitRunner, _ item: DeleteItem) async -> String? {
  let ref = item.remote != nil ? "refs/remotes/\(item.name)" : "refs/heads/\(item.name)"
  guard let at = (await git.probe(["rev-parse", "--verify", "-q", ref]))?.trimmingCharacters(in: .whitespacesAndNewlines), !at.isEmpty else { return String(localized: "it does not exist any more", bundle: .module) }
  return at == item.hash ? nil : String(localized: "it has new commits since the list was read", bundle: .module)
}

public func deleteBranches(_ git: GitRunner, _ items: [DeleteItem]) async -> BulkDeletion {
  var deleted: [DeleteItem] = []
  var skipped: [String] = []
  // Local branches are independent. A remote that fails once will fail again, so the first remote failure ends the run.
  for item in items.filter({ $0.remote == nil }) + items.filter({ $0.remote != nil }) {
    if let changed = await unchanged(git, item) {
      skipped.append("\(item.name): \(changed)")
      continue
    }
    do {
      if let remote = item.remote { try await deleteRemoteBranch(git, remote: remote, name: item.name) } else { _ = try await git.run(["branch", "-D", "--", item.name]) }
      deleted.append(item)
    } catch {
      skipped.append("\(item.name): \((error as? GitError)?.message ?? "\(error)")")
      if item.remote != nil { break }
    }
  }
  let lost = deleted.filter { $0.unmerged && $0.remote == nil }.prefix(maxReported)
  let was = lost.map { String(localized: "\($0.name) was at \(shortHash($0.hash))", bundle: .module) }.joined(separator: ", ")
  let recover = lost.isEmpty ? "" : " " + String(localized: "To bring one back: \(was).", bundle: .module)
  if skipped.isEmpty {
    return BulkDeletion(deleted: deleted, skipped: [], message: "\(String(localized: "Deleted \(deleted.count) branches.", bundle: .module))\(recover)")
  }
  let more = skipped.count > maxReported ? " \(andMoreText(skipped.count - maxReported))" : ""
  return BulkDeletion(deleted: deleted, skipped: skipped,
                      message: "\(String(localized: "Deleted \(deleted.count) of \(items.count).", bundle: .module)) \(skipped.prefix(maxReported).joined(separator: "; "))\(more).\(recover)")
}

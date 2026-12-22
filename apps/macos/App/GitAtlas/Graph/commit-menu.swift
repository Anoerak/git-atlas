import GitAtlasKit
import SwiftUI

extension RepoModel {
  // The branch HEAD is on; nil when it is detached.
  var headName: String? { graph?.headName }
  var headHash: String? { graph?.headHash }
  var localBranchNames: [String] { refs?.branches.map(\.name) ?? [] }
  func branchTips(at hash: String) -> [String] { refs?.branches.filter { $0.hash == hash }.map(\.name) ?? [] }
}

// The right-click menu of a commit, in the window and in the notch. What it does to "this branch" is done to the one that is checked out.
struct CommitMenu: View {
  let repo: RepoModel
  let row: GraphRow

  var body: some View {
    let isHead = row.hash == repo.headHash
    let current = repo.headName
    let name = current ?? "HEAD"
    let isMerge = row.parents.count > 1
    Button("Checkout Commit (Detached)…") { Task { await repo.checkout(row.hash, kind: .commit) } }.disabled(isHead)
    Button("Create Branch Here…") { Task { await repo.createBranch(from: row.hash) } }
    Button("Create Tag Here…") { Task { await repo.createTag(at: row.hash) } }
    Divider()
    Button("Merge into \(name)…") { Task { await repo.merge(row.hash) } }.disabled(isHead || current == nil)
    Button("Rebase \(name) onto This…") { Task { await repo.rebase(onto: row.hash) } }.disabled(isHead || current == nil)
    Button("Interactive Rebase \(name) onto This…") { Task { await repo.openRebase(onto: row.hash) } }.disabled(isHead || current == nil)
    Button("Cherry-pick…") { Task { await repo.cherryPick(row.hash, isMerge: isMerge) } }.disabled(isHead)
    Menu("Cherry-pick onto Branch") {
      ForEach(repo.localBranchNames, id: \.self) { branch in Button(branch) { Task { await repo.openPick(hash: row.hash, target: branch) } } }
    }.disabled(repo.localBranchNames.isEmpty)
    Menu("Move Branch Here") {
      ForEach(repo.localBranchNames.filter { !repo.branchTips(at: row.hash).contains($0) }, id: \.self) { branch in Button(branch) { Task { await repo.openMove(branch: branch, hash: row.hash) } } }
    }.disabled(repo.localBranchNames.filter { !repo.branchTips(at: row.hash).contains($0) }.isEmpty)
    Button("Revert…") { Task { await repo.revert(row.hash, isMerge: isMerge) } }
    Menu("Reset \(name) to Here") {
      Button("Soft: Keep Changes Staged") { Task { await repo.reset(to: row.hash, mode: .soft) } }
      Button("Mixed: Keep Changes Unstaged") { Task { await repo.reset(to: row.hash, mode: .mixed) } }
      Button("Hard: Discard All Changes", role: .destructive) { Task { await repo.reset(to: row.hash, mode: .hard) } }
    }.disabled(current == nil)
    Divider()
    Button(repo.isPinned(row.hash) ? "Unpin Commit" : "Pin Commit…") { Task { await repo.setPinned(row.hash, subject: row.subject, pinned: !repo.isPinned(row.hash)) } }
    if let pending = repo.pendingCompare, pending != row.hash {
      Button("Compare with \(shortHash(pending))") { Task { await repo.compareSelected(with: row.hash) } }
    } else if repo.pendingCompare == row.hash {
      Button("Clear Compare Selection") { repo.clearCompareSelection() }
    } else {
      Button("Select for Compare") { repo.selectForCompare(row.hash) }
    }
    Button("Compare with HEAD") { Task { await repo.openCompare(base: "HEAD", target: row.hash, mode: .mergeBase) } }.disabled(isHead)
    Button("Compare with Working Tree") { Task { await repo.openCompare(base: row.hash, target: "HEAD", mode: .workingTree) } }
    Button("Where Did This Go?…") { Task { await repo.openWhere(row.hash) } }
    Divider()
    Button("Copy Commit Hash") { repo.copy(row.hash) }
    Button("Copy Message") { Task { await repo.copyMessage(of: row.hash) } }
    Button("Open on Remote") { Task { await repo.openOnRemote(row.hash) } }
  }
}

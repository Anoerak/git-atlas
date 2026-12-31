import Foundation

// "4 commits come in · 5 files change"; the line counts are drawn separately in colour.
public func incomingSummary(_ preview: MergePreview) -> String {
  if preview.incomingCount == 0 { return String(localized: "Already up to date. Nothing to merge.", bundle: .module) }
  let commits = String(localized: "\(preview.incomingCount) commits come in", bundle: .module)
  return "\(commits) · \(String(localized: "\(preview.files) files change", bundle: .module))"
}

public func mergeConflictTitle(_ count: Int) -> String { String(localized: "\(count) files would conflict", bundle: .module) }

public func mergeConfirmLabel(_ preview: MergePreview?) -> String {
  let count = preview?.conflicts.count ?? 0
  return count > 0 ? String(localized: "Merge, then resolve \(count) conflicts", bundle: .module) : String(localized: "Merge", bundle: .module)
}

// Says whether the uncommitted changes sit in files that the merge also changes.
public func overlapText(_ preview: MergePreview) -> String {
  let (uncommitted, overlap) = (preview.uncommitted, preview.overlap)
  if overlap.isEmpty { return String(localized: "Your \(uncommitted) uncommitted changes do not overlap with this merge", bundle: .module) }
  let changes = String(localized: "\(uncommitted) uncommitted changes", bundle: .module)
  return String(localized: "\(overlap.count) of your \(changes) are in files this merge also changes", bundle: .module)
}

// A merge commit cannot start while anything is staged, even in unrelated files; a fast-forward only minds the files it changes.
public func stagedBlock(_ preview: MergePreview, mode: MergeMode) -> String? {
  let count = preview.staged.count
  let makesCommit = !preview.fastForward || mode == .noFastForward
  if !makesCommit || count == 0 || preview.incomingCount == 0 || preview.error != nil { return nil }
  return String(localized: "\(count) staged changes block a merge commit. Commit, stash or unstage them first.", bundle: .module)
}

public func fastForwardHint(_ preview: MergePreview?) -> String {
  guard let preview else { return "git merge" }
  return preview.fastForward ? String(localized: "The branch can fast-forward, so no merge commit is created.", bundle: .module) : String(localized: "Both branches have new commits, so a merge commit is created anyway.", bundle: .module)
}

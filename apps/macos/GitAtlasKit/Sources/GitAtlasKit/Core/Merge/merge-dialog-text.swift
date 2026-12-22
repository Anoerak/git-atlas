import Foundation

private func plural(_ count: Int, _ one: String) -> String { "\(count) \(one)\(count == 1 ? "" : "s")" }

// "4 commits come in · 5 files change"; the line counts are drawn separately in colour.
public func incomingSummary(_ preview: MergePreview) -> String {
  if preview.incomingCount == 0 { return "Already up to date. Nothing to merge." }
  let commits = "\(plural(preview.incomingCount, "commit")) \(preview.incomingCount == 1 ? "comes" : "come") in"
  return "\(commits) · \(plural(preview.files, "file")) \(preview.files == 1 ? "changes" : "change")"
}

public func mergeConflictTitle(_ count: Int) -> String { "\(plural(count, "file")) would conflict" }

public func mergeConfirmLabel(_ preview: MergePreview?) -> String {
  let count = preview?.conflicts.count ?? 0
  return count > 0 ? "Merge, then resolve \(plural(count, "conflict"))" : "Merge"
}

// Says whether the uncommitted changes sit in files that the merge also changes.
public func overlapText(_ preview: MergePreview) -> String {
  let (uncommitted, overlap) = (preview.uncommitted, preview.overlap)
  if overlap.isEmpty { return "Your \(plural(uncommitted, "uncommitted change")) \(uncommitted == 1 ? "does" : "do") not overlap with this merge" }
  return "\(overlap.count) of your \(plural(uncommitted, "uncommitted change")) \(overlap.count == 1 ? "is" : "are") in files this merge also changes"
}

// A merge commit cannot start while anything is staged, even in unrelated files; a fast-forward only minds the files it changes.
public func stagedBlock(_ preview: MergePreview, mode: MergeMode) -> String? {
  let count = preview.staged.count
  let makesCommit = !preview.fastForward || mode == .noFastForward
  if !makesCommit || count == 0 || preview.incomingCount == 0 || preview.error != nil { return nil }
  return "\(plural(count, "staged change")) \(count == 1 ? "blocks" : "block") a merge commit. Commit, stash or unstage \(count == 1 ? "it" : "them") first."
}

public func fastForwardHint(_ preview: MergePreview?) -> String {
  guard let preview else { return "git merge" }
  return preview.fastForward ? "The branch can fast-forward, so no merge commit is created." : "Both branches have new commits, so a merge commit is created anyway."
}

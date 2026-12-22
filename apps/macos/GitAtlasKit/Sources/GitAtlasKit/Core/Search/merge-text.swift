import Foundation

private func plural(_ count: Int, _ one: String) -> String { "\(count) \(one)\(count == 1 ? "" : "s")" }

public struct MergeBanner: Equatable, Sendable {
  public var warns: Bool
  public var title: String
  public var text: String
}

// The banner of Compare, which looks at the merge of the compared branch into the base.
public func mergeBanner(_ preview: MergePreview) -> MergeBanner? {
  let (base, target) = (preview.base, preview.target)
  if let error = preview.error { return MergeBanner(warns: true, title: "Cannot be merged", text: error) }
  if !preview.supported || preview.incomingCount == 0 { return nil }
  let checked = " Checked with git merge-tree, nothing was changed."
  if !preview.conflicts.isEmpty {
    return MergeBanner(warns: true, title: "Would conflict in \(plural(preview.conflicts.count, "file"))", text: "Merging \(target) into \(base) would stop on conflicts.\(checked)")
  }
  let size = "\(plural(preview.incomingCount, "commit")), \(plural(preview.files, "file"))"
  return MergeBanner(warns: false, title: "Merges cleanly", text: "Merging \(target) into \(base) has no conflicts: \(size).\(checked)")
}

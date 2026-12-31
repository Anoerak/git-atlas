import Foundation


public struct MergeBanner: Equatable, Sendable {
  public var warns: Bool
  public var title: String
  public var text: String
}

// The banner of Compare, which looks at the merge of the compared branch into the base.
public func mergeBanner(_ preview: MergePreview) -> MergeBanner? {
  let (base, target) = (preview.base, preview.target)
  if let error = preview.error { return MergeBanner(warns: true, title: String(localized: "Cannot be merged", bundle: .module), text: error) }
  if !preview.supported || preview.incomingCount == 0 { return nil }
  let checked = String(localized: "Checked with git merge-tree, nothing was changed.", bundle: .module)
  if !preview.conflicts.isEmpty {
    return MergeBanner(warns: true, title: String(localized: "Would conflict in \(filesText(preview.conflicts.count))", bundle: .module), text: "\(String(localized: "Merging \(target) into \(base) would stop on conflicts.", bundle: .module)) \(checked)")
  }
  let size = "\(commitsText(preview.incomingCount)), \(filesText(preview.files))"
  return MergeBanner(warns: false, title: String(localized: "Merges cleanly", bundle: .module), text: "\(String(localized: "Merging \(target) into \(base) has no conflicts: \(size).", bundle: .module)) \(checked)")
}

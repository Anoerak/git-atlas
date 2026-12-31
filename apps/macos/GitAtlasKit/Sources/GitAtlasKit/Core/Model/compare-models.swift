import Foundation

public enum CompareMode: String, CaseIterable, Codable, Sendable {
  case tips
  case mergeBase = "merge-base"
  case workingTree = "working-tree"

  public var label: String {
    switch self {
    case .tips: String(localized: "Tips", bundle: .module)
    case .mergeBase: String(localized: "Since split", bundle: .module)
    case .workingTree: String(localized: "Working tree", bundle: .module)
    }
  }

  public var note: String {
    switch self {
    case .tips: String(localized: "The files that differ between the two refs as they are now.", bundle: .module)
    case .mergeBase: String(localized: "What the branch changed since it split from the base (git diff base...branch).", bundle: .module)
    case .workingTree: String(localized: "The base against your working tree, with your uncommitted changes.", bundle: .module)
    }
  }
}

public struct CompareData: Equatable, Sendable {
  public var base: String
  public var target: String
  public var mode: CompareMode
  public var mergeBase: String?
  public var onlyInTarget: [CommitRecord]
  public var onlyInBase: [CommitRecord]
  public var targetCount: Int
  public var baseCount: Int
  public var files: [FileChange]
  public var additions: Int
  public var deletions: Int
}

// What merging `target` into `base` would do, worked out without touching the repository.
public struct MergePreview: Equatable, Sendable {
  // False when git is older than 2.38, which has no merge-tree --write-tree.
  public var supported = true
  public var base: String
  public var target: String
  public var conflicts: [String] = []
  // Why the preview could not be worked out, such as unrelated histories.
  public var error: String?
  // Commits that come in, newest first; incomingCount can be larger than the list.
  public var incoming: [String] = []
  public var incomingCount = 0
  public var files = 0
  public var additions = 0
  public var deletions = 0
  // The base is an ancestor of the target, so the merge can fast-forward.
  public var fastForward = false
  // Uncommitted files that the merge would also change.
  public var overlap: [String] = []
  // Paths with staged changes: git will not create a merge commit while the index differs from HEAD.
  public var staged: [String] = []
  public var uncommitted = 0
}

public enum DiffLineKind: Sendable { case context, added, removed, note, conflict }

public struct DiffLine: Equatable, Sendable {
  public var kind: DiffLineKind
  public var oldNumber: Int?
  public var newNumber: Int?
  public var text: String
}

public struct DiffHunk: Equatable, Sendable {
  // The `@@ -a,b +c,d @@` line, or a short description for a file read from the working tree.
  public var header: String
  // The function or heading git names after the range.
  public var section: String
  public var lines: [DiffLine]
}

public struct FileDiff: Equatable, Sendable {
  public var path: String
  public var oldPath: String?
  public var hunks: [DiffHunk] = []
  public var binary = false
  // Why there is nothing to show, when there is nothing.
  public var note: String?
  public var additions = 0
  public var deletions = 0
  // The file has more lines than the panel draws.
  public var truncated = false

  public init(path: String, oldPath: String? = nil) {
    self.path = path
    self.oldPath = oldPath
  }
}

// Where a changed file was listed, so the two sides of its diff are the ones the VS Code extension compares.
public enum DiffTarget: Equatable, Sendable {
  // `parent` is the first parent, nil for a root commit.
  case commit(hash: String, parent: String?, file: FileChange)
  case staged(FileChange)
  case unstaged(FileChange)
  case untracked(FileChange)
  case conflicted(FileChange)
  case compare(base: String, target: String, mode: CompareMode, file: FileChange)

  public var file: FileChange {
    switch self {
    case .commit(_, _, let file), .staged(let file), .unstaged(let file), .untracked(let file), .conflicted(let file), .compare(_, _, _, let file): file
    }
  }

  public var isWorkingTree: Bool {
    switch self {
    case .commit, .compare: false
    default: true
    }
  }
}

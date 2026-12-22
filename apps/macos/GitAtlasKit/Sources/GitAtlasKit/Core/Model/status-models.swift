// M modified, A added, D deleted, R renamed, C copied, T type change, U untracked, X conflicted
public enum ChangeStatus: String, Codable, Sendable { case M, A, D, R, C, T, U, X }

public struct FileChange: Codable, Equatable, Sendable {
  public var path: String
  public var oldPath: String?
  public var status: ChangeStatus
  public var additions: Int?
  public var deletions: Int?
}

public enum OperationKind: String, Codable, Sendable {
  case merge
  case rebase
  case cherryPick = "cherry-pick"
  case revert
}

public enum RebaseReason: String, Codable, Sendable { case conflict, edit, failed }

// How far a rebase that stopped has come, read from git's own state files.
public struct RebaseProgress: Codable, Equatable, Sendable {
  public var step: Int
  public var total: Int
  public var branch: String?
  public var onto: String
  public var stoppedHash: String?
  public var stoppedSubject: String
  // Why it waits: files to resolve, a commit to amend, or a command that failed.
  public var reason: RebaseReason
  // The uncommitted changes are put away and come back when the rebase ends.
  public var autostash: Bool
}

public struct StatusData: Codable, Equatable, Sendable {
  public var branch: String?
  public var upstream: String?
  public var ahead: Int
  public var behind: Int
  public var headHash: String?
  public var operation: OperationKind?
  public var rebase: RebaseProgress?
  // Epoch milliseconds of the last fetch or pull, nil if this clone never fetched.
  public var fetchedAt: Double?
  public var staged: [FileChange]
  public var changed: [FileChange]
  public var untracked: [FileChange]
  public var conflicted: [FileChange]
}

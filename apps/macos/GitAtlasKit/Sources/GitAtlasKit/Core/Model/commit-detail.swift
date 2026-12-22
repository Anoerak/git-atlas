public struct CommitDetail: Codable, Equatable, Sendable {
  public var hash: String
  public var parents: [String]
  public var authorName: String
  public var authorEmail: String
  public var authorTime: Int
  public var subject: String
  public var committerName: String
  public var committerTime: Int
  public var body: String
}

// A commit as the details pane shows it: the message, and its files against the first parent.
public struct CommitView: Codable, Equatable, Sendable {
  public var detail: CommitDetail
  public var files: [FileChange]
  public var authorAvatar: String
}

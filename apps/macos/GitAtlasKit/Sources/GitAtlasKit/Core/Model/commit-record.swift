public struct CommitRecord: Codable, Equatable, Sendable {
  public var hash: String
  public var parents: [String]
  public var authorName: String
  public var authorEmail: String
  public var authorTime: Int
  public var subject: String
}

public let shortHashLength = 7

public func shortHash(_ hash: String) -> String { String(hash.prefix(shortHashLength)) }

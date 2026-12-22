import Foundation

public enum NotesGroup: String, Codable, CaseIterable, Sendable { case pullRequest = "pull-request", author, none }

public struct NotesOptions: Equatable, Sendable {
  public var group: NotesGroup
  public var hash: Bool
  public var author: Bool
  public var body: Bool
  public init(group: NotesGroup = .pullRequest, hash: Bool = true, author: Bool = true, body: Bool = false) {
    self.group = group
    self.hash = hash
    self.author = author
    self.body = body
  }
}

// The commits between two refs, newest first, as git log from..to lists them.
public struct NotesData: Equatable, Sendable {
  public var from: String
  public var to: String
  public var commits: [CommitWithBody]
  public var truncated: Bool
  public init(from: String, to: String, commits: [CommitWithBody], truncated: Bool) {
    self.from = from
    self.to = to
    self.commits = commits
    self.truncated = truncated
  }
}

public struct NotesSummary: Equatable, Sendable {
  public var commits: Int
  public var changes: Int
  public var pullRequests: Int
  public var authors: Int
}

public struct NotesResult: Equatable, Sendable {
  public var markdown: String
  public var lines: Int
  public var summary: NotesSummary
}

public let notesLimit = 2000

// The commits that `to` has and `from` does not, newest first, with their bodies for pull request titles.
public func readNotes(_ git: GitRunner, from: String, to: String) async throws -> NotesData {
  let output = try await git.run(["log", "-z", "--no-color", "--date-order", "--max-count=\(notesLimit + 1)", "--format=\(bodyFormat)", "\(from)..\(to)", "--"])
  let all = parseLogWithBody(output)
  return NotesData(from: from, to: to, commits: Array(all.prefix(notesLimit)), truncated: all.count > notesLimit)
}

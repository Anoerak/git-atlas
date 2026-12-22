// A commit set aside to come back to; kept on this machine per repository and never written to git.
public struct Pin: Codable, Equatable, Sendable, Identifiable {
  public var hash: String
  // The subject when it was pinned, so the entry still reads well if the commit is gone.
  public var subject: String
  public var note: String
  public var time: Double
  public var id: String { hash }

  public init(hash: String, subject: String, note: String, time: Double) {
    self.hash = hash
    self.subject = subject
    self.note = note
    self.time = time
  }
}

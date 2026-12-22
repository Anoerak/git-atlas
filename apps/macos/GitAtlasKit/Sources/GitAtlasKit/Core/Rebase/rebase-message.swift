import Foundation

// A commit message as the subject and the description the editor shows apart.
public struct MessageParts: Equatable, Sendable {
  public var subject: String
  public var description: String
  public init(subject: String, description: String) { self.subject = subject; self.description = description }
}

public func splitMessage(_ text: String) -> MessageParts {
  let lines = text.trimmingCharacters(in: .whitespacesAndNewlines).components(separatedBy: "\n")
  return MessageParts(subject: lines.first ?? "", description: lines.dropFirst().joined(separator: "\n").trimmingCharacters(in: .whitespacesAndNewlines))
}

// An empty subject takes the fallback, so a description alone does not leave a commit without a title.
public func composeMessage(_ parts: MessageParts, fallbackSubject: String) -> String {
  let trimmed = parts.subject.trimmingCharacters(in: .whitespacesAndNewlines)
  let subject = trimmed.isEmpty ? fallbackSubject : trimmed
  let description = parts.description.trimmingCharacters(in: .whitespacesAndNewlines)
  return description.isEmpty ? subject : "\(subject)\n\n\(description)"
}

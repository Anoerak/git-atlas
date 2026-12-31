import Foundation

// What the inbox gathers, what it shows and what it counts. Ported from the Linux app.
public enum InboxMode: String, CaseIterable, Sendable {
  // Read and unread, without the ones marked as done: the inbox as github.com shows it.
  case all
  case unread
  // GitHub's own filter: threads the person takes part in or is mentioned in.
  case participating

  // `is_done=false` needs `all=true`, or only unread threads come back.
  var query: String {
    switch self {
    case .all: "all=true&is_done=false&"
    case .unread: ""
    case .participating: "all=true&is_done=false&participating=true&"
    }
  }
}

public struct InboxScope: Equatable, Sendable {
  // The reasons that ask something of the person: what the narrow count counts.
  public static let needsYou: Set<String> = ["review_requested", "mention", "team_mention", "assign"]

  public var mode = InboxMode.all
  public var hiddenReasons: Set<String> = []
  // "owner" for all of an owner's repositories, or "owner/name", in lower case.
  public var hiddenPlaces: [String] = []
  public var countOwn = false

  public init(mode: InboxMode = .all, hiddenReasons: Set<String> = [], hiddenPlaces: [String] = [], countOwn: Bool = false) {
    self.mode = mode
    self.hiddenReasons = hiddenReasons
    self.hiddenPlaces = hiddenPlaces
    self.countOwn = countOwn
  }

  public func hides(_ item: GithubNotification) -> Bool {
    if hiddenReasons.contains(item.reason) { return true }
    let repo = item.repo.lowercased()
    return hiddenPlaces.contains { $0.contains("/") ? repo == $0 : repo.split(separator: "/").first.map(String.init) == $0 }
  }

  // Shown, and with the narrow count on, one that asks something of the person.
  public func counts(_ item: GithubNotification) -> Bool {
    !hides(item) && (!countOwn || Self.needsYou.contains(item.reason))
  }

  public func shown(_ items: [GithubNotification]) -> [GithubNotification] { items.filter { !hides($0) } }
  public func counted(_ items: [GithubNotification]) -> [GithubNotification] { items.filter(counts) }
}

// "owner" or "owner/name" in lower case, or nil when the text cannot be one. A pasted address of the repository is taken as what
// it names.
public func inboxPlace(_ text: String) -> String? {
  var text = text.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
  for prefix in ["https://github.com/", "http://github.com/"] where text.hasPrefix(prefix) { text.removeFirst(prefix.count) }
  while text.hasSuffix("/") { text.removeLast() }
  if text.hasSuffix(".git") { text.removeLast(4) }
  let parts = text.split(separator: "/", omittingEmptySubsequences: false)
  let allowed = CharacterSet(charactersIn: "abcdefghijklmnopqrstuvwxyz0123456789-_.")
  let fine = parts.allSatisfy { !$0.isEmpty && $0.count <= 100 && !$0.hasPrefix(".") && $0.unicodeScalars.allSatisfy(allowed.contains) }
  return (parts.count == 1 || parts.count == 2) && fine ? text : nil
}

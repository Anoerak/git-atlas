import Foundation

// GitHub's eight, in the order it offers them.
public enum ReactionKind: String, CaseIterable, Sendable {
  case thumbsUp = "THUMBS_UP", thumbsDown = "THUMBS_DOWN", laugh = "LAUGH", hooray = "HOORAY"
  case confused = "CONFUSED", heart = "HEART", rocket = "ROCKET", eyes = "EYES"

  public var emoji: String {
    switch self {
    case .thumbsUp: "\u{1F44D}"
    case .thumbsDown: "\u{1F44E}"
    case .laugh: "\u{1F604}"
    case .hooray: "\u{1F389}"
    case .confused: "\u{1F615}"
    case .heart: "\u{2764}\u{FE0F}"
    case .rocket: "\u{1F680}"
    case .eyes: "\u{1F440}"
    }
  }

  public var label: String {
    switch self {
    case .thumbsUp: "Thumbs up"
    case .thumbsDown: "Thumbs down"
    case .laugh: "Laugh"
    case .hooray: "Hooray"
    case .confused: "Confused"
    case .heart: "Heart"
    case .rocket: "Rocket"
    case .eyes: "Eyes"
    }
  }
}

public struct Reaction: Equatable, Sendable {
  public var kind: ReactionKind
  public var count: Int
  public var mine: Bool
}

// What the person may do to one comment, with its text as written, which is what gets edited.
public struct CommentAccess: Equatable, Sendable {
  public var body: String
  public var canUpdate: Bool
  public var canDelete: Bool
  public var canReact: Bool
  public var reactions: [Reaction]
  // A comment on the diff, which GitHub changes through other calls than a comment on the page.
  public var inThread: Bool
}

// Kinds nobody gave are left out, as are kinds GitHub added since.
func mapReactions(_ groups: JSON) -> [Reaction] {
  groups.array.compactMap { group in
    guard let kind = group["content"].string.flatMap(ReactionKind.init(rawValue:)), let count = group["reactors"]["totalCount"].int, count > 0 else { return nil }
    return Reaction(kind: kind, count: count, mine: group["viewerHasReacted"].bool == true)
  }
}

func mapCommentAccess(_ node: JSON, inThread: Bool) -> (String, CommentAccess)? {
  guard let id = node["id"].string, !id.isEmpty else { return nil }
  return (id, CommentAccess(
    body: node["body"].string ?? "", canUpdate: node["viewerCanUpdate"].bool == true, canDelete: node["viewerCanDelete"].bool == true,
    canReact: node["viewerCanReact"].bool == true, reactions: mapReactions(node["reactionGroups"]), inThread: inThread))
}

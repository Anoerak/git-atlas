import Foundation

public struct WhereCommit: Equatable, Sendable {
  public var hash: String
  public var subject: String
  public var author: String
  public var time: Int
  public init(hash: String, subject: String, author: String, time: Int) {
    self.hash = hash
    self.subject = subject
    self.author = author
    self.time = time
  }
}

public struct WhereTag: Equatable, Sendable {
  public var name: String
  public var time: Int
  public init(name: String, time: Int) {
    self.name = name
    self.time = time
  }
}

public struct WhereReach: Equatable, Sendable {
  public var branch: String
  public var via: WhereCommit
  public init(branch: String, via: WhereCommit) {
    self.branch = branch
    self.via = via
  }
}

// What git said about where a commit went; the reader collects it and buildWhere turns it into the story.
public struct WhereFacts: Equatable, Sendable {
  public var commit: WhereCommit
  // The main branch as the graph names it, such as main; nil when the repository has none.
  public var base: String?
  public var inBase: Bool
  // The commit is on the first-parent line of the base itself.
  public var direct: Bool
  public var writtenOn: String?
  // The merge that brought the commit into the base.
  public var merge: WhereCommit?
  public var reached: [WhereReach]
  public var have: [String]
  public var missing: [String]
  // Tags that contain the commit, oldest first.
  public var tags: [WhereTag]
  public var latestTag: WhereTag?

  public init(
    commit: WhereCommit, base: String?, inBase: Bool, direct: Bool, writtenOn: String?, merge: WhereCommit?, reached: [WhereReach],
    have: [String], missing: [String], tags: [WhereTag], latestTag: WhereTag?
  ) {
    self.commit = commit
    self.base = base
    self.inBase = inBase
    self.direct = direct
    self.writtenOn = writtenOn
    self.merge = merge
    self.reached = reached
    self.have = have
    self.missing = missing
    self.tags = tags
    self.latestTag = latestTag
  }
}

public struct WhereStep: Equatable, Sendable {
  public var strong: String
  public var rest: String
  // A branch drawn as a chip after the text.
  public var chip: String?
  public var detail: String
  // A step that did not happen yet is drawn dashed.
  public var pending: Bool
}

public struct WhereStats: Equatable, Sendable {
  public var branches: Int
  public var tags: Int
  public var pullRequest: Int?
}

public struct WhereData: Equatable, Sendable {
  public var hash: String
  public var subject: String
  public var author: String
  public var time: Int
  public var stats: WhereStats
  public var steps: [WhereStep]
  public var have: [String]
  public var missing: [String]
  // The same story as plain text, for the Copy button.
  public var text: String
}

// The extension's `'all' | string[]`: JSON is the string "all" or an array of branch names.
public enum BranchFilter: Codable, Equatable, Sendable {
  case all
  case only([String])

  public init(from decoder: Decoder) throws {
    let box = try decoder.singleValueContainer()
    if let names = try? box.decode([String].self) { self = .only(names) } else { _ = try box.decode(String.self); self = .all }
  }

  public func encode(to encoder: Encoder) throws {
    var box = encoder.singleValueContainer()
    switch self {
    case .all: try box.encode("all")
    case .only(let names): try box.encode(names)
    }
  }
}

public struct GraphFilter: Codable, Equatable, Sendable {
  public var branches: BranchFilter = .all
  public var remotes = true
  public var tags = true
  public var stashes = true
  // Follow only the first parent of each merge, which hides what was merged in.
  public var firstParent = false

  public init(branches: BranchFilter = .all, remotes: Bool = true, tags: Bool = true, stashes: Bool = true, firstParent: Bool = false) {
    self.branches = branches
    self.remotes = remotes
    self.tags = tags
    self.stashes = stashes
    self.firstParent = firstParent
  }
}

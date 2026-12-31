import Foundation

public enum SearchMode: String, CaseIterable, Codable, Sendable {
  case message, author, hash, content, file

  public var label: String {
    switch self {
    case .message: String(localized: "Message", bundle: .module)
    case .author: String(localized: "Author", bundle: .module)
    case .hash: String(localized: "Hash", bundle: .module)
    case .content: String(localized: "Content", bundle: .module)
    case .file: String(localized: "File", bundle: .module)
    }
  }

  // What each mode looks at, shown next to the filters.
  public var note: String {
    switch self {
    case .message: String(localized: "Message finds commits whose subject or body contains this text.", bundle: .module)
    case .author: String(localized: "Author finds commits by author name or email.", bundle: .module)
    case .hash: String(localized: "Hash finds commits by the start of their hash, four characters or more.", bundle: .module)
    case .content: String(localized: "Content finds commits that added or removed this text (git log -S).", bundle: .module)
    case .file: String(localized: "File finds commits that touched a file whose path contains this text.", bundle: .module)
    }
  }
}

public enum DateRange: String, CaseIterable, Codable, Sendable {
  case any, week, month, quarter, year

  public var label: String {
    switch self {
    case .any: String(localized: "Any time", bundle: .module)
    case .week: String(localized: "Past week", bundle: .module)
    case .month: String(localized: "Past month", bundle: .module)
    case .quarter: String(localized: "Past 3 months", bundle: .module)
    case .year: String(localized: "Past year", bundle: .module)
    }
  }
}

public let searchLimit = 200

public struct SearchQuery: Equatable, Sendable {
  public var text = ""
  public var mode = SearchMode.message
  public var matchCase = false
  public var regex = false
  // Narrows every mode except author.
  public var author: String?
  public var range = DateRange.any
  public var path: String?
  public var scope = GraphFilter()

  public init(text: String = "", mode: SearchMode = .message, matchCase: Bool = false, regex: Bool = false, author: String? = nil, range: DateRange = .any, path: String? = nil, scope: GraphFilter = GraphFilter()) {
    self.text = text
    self.mode = mode
    self.matchCase = matchCase
    self.regex = regex
    self.author = author
    self.range = range
    self.path = path
    self.scope = scope
  }
}

// A file that made a content or file search match, with the first matching line for content.
public struct SearchMatch: Equatable, Sendable {
  public var path: String
  public var line: String?
}

public struct SearchHit: Equatable, Identifiable, Sendable {
  public var hash: String
  public var subject: String
  public var authorName: String
  public var avatar: String
  public var authorTime: Int
  // The part of the message body that matched, when the subject did not.
  public var snippet: String?
  public var matches: [SearchMatch]
  public var id: String { hash }
}

public struct SearchResult: Equatable, Sendable {
  public var hits: [SearchHit] = []
  // Commits in the searched history.
  public var scanned = 0
  public var truncated = false
  public var error: String?
  public init(hits: [SearchHit] = [], scanned: Int = 0, truncated: Bool = false, error: String? = nil) {
    self.hits = hits
    self.scanned = scanned
    self.truncated = truncated
    self.error = error
  }
}

// A commit with its message body, for the searches that read it.
public struct CommitWithBody: Equatable, Sendable {
  public var record: CommitRecord
  public var body: String
  public init(record: CommitRecord, body: String) {
    self.record = record
    self.body = body
  }
}

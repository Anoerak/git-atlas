import Foundation

private let maxSnippet = 140

// Where the query matches inside `text`, for drawing marks. Hash and file searches match the text as typed.
public func matchRanges(in text: String, query: SearchQuery) -> [Range<String.Index>] {
  if query.text.isEmpty { return [] }
  let asRegex = query.regex && query.mode != .hash && query.mode != .file
  let pattern = asRegex ? query.text : NSRegularExpression.escapedPattern(for: query.text)
  guard let expression = try? NSRegularExpression(pattern: pattern, options: query.matchCase ? [] : [.caseInsensitive]) else { return [] }
  return expression.matches(in: text, range: NSRange(text.startIndex..., in: text)).compactMap { match in
    match.range.length > 0 ? Range(match.range, in: text) : nil
  }
}

// The first line of the body that matched, for a message search whose subject did not.
func bodySnippet(_ commit: CommitWithBody, _ query: SearchQuery) -> String? {
  guard query.mode == .message, matchRanges(in: commit.record.subject, query: query).isEmpty else { return nil }
  guard let row = commit.body.components(separatedBy: "\n").first(where: { !matchRanges(in: $0, query: query).isEmpty })?.trimmingCharacters(in: .whitespaces) else { return nil }
  return row.count > maxSnippet ? String(row.prefix(maxSnippet)) + "…" : row
}

func toHit(_ commit: CommitWithBody, _ query: SearchQuery, _ found: [SearchMatch]) -> SearchHit {
  SearchHit(hash: commit.record.hash, subject: commit.record.subject, authorName: commit.record.authorName, avatar: avatarKey(commit.record.authorEmail),
            authorTime: commit.record.authorTime, snippet: bodySnippet(commit, query), matches: found)
}

private func number(_ value: Int) -> String { value.formatted(.number.locale(Locale(identifier: "en_US"))) }

// The line under the search box: how much history was searched and how much of it is on screen.
public func describeSearch(_ result: SearchResult?, loaded: Int, loading: Bool) -> String {
  guard let result else { return loading ? String(localized: "Searching the whole history...", bundle: .module) : "" }
  if let error = result.error { return error }
  if result.hits.isEmpty { return String(localized: "No commits match in the whole history of \(number(result.scanned)) commits.", bundle: .module) }
  let shown = result.truncated ? String(localized: "The newest \(number(result.hits.count)) matches", bundle: .module) : commitsText(result.hits.count)
  return String(localized: "\(shown) in the whole history of all branches, not only the \(number(loaded)) loaded in the graph.", bundle: .module)
}

public func describeSearchFoot(_ result: SearchResult?) -> String {
  guard let result, result.error == nil, !result.hits.isEmpty else { return "" }
  let hits = commitsText(result.hits.count)
  let shown = result.truncated ? String(localized: "\(hits) or more", bundle: .module) : hits
  return String(localized: "\(shown) in \(number(result.scanned)). Click a result to load the graph down to it and select it.", bundle: .module)
}

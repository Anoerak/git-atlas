import Foundation

private let since: [DateRange: String] = [.week: "1.week.ago", .month: "1.month.ago", .quarter: "3.months.ago", .year: "12.months.ago"]
private let noQuotes = ["-c", "core.quotepath=false"]

private func escapeRegex(_ text: String) -> String { text.replacingOccurrences(of: #"[.*+?^${}()|\[\]\\]"#, with: #"\\$0"#, options: .regularExpression) }
private func escapeGlob(_ text: String) -> String { text.replacingOccurrences(of: #"[*?\[\\]"#, with: #"\\$0"#, options: .regularExpression) }

// The commit-level condition of a message, author or content search.
func matchArgs(_ query: SearchQuery) -> [String] {
  switch query.mode {
  case .message: ["--grep=\(query.text)"]
  case .author: ["--author=\(query.text)"]
  case .content: !query.regex && query.matchCase ? ["-S\(query.text)"] : ["-G\(query.regex ? query.text : escapeRegex(query.text))"]
  case .hash, .file: []
  }
}

func pathspecs(_ query: SearchQuery) -> [String] {
  if query.mode == .file { return ["\(query.matchCase ? ":(glob)" : ":(icase)")*\(escapeGlob(query.text))*"] }
  if let path = query.path, !path.isEmpty { return [path] }
  return []
}

// Case and regex flags apply to the query and to the author filter alike.
private func patternFlags(_ query: SearchQuery) -> [String] {
  [query.regex ? "--extended-regexp" : "--fixed-strings"] + (query.matchCase ? [] : ["--regexp-ignore-case"])
}

// Asks for one commit more than `limit` so the caller can tell whether there are more matches.
func buildSearchArgs(_ query: SearchQuery, limit: Int) -> [String] {
  var filters: [String] = []
  if let author = query.author, !author.isEmpty, query.mode != .author { filters.append("--author=\(author)") }
  if let date = since[query.range] { filters.append("--since=\(date)") }
  return noQuotes + ["log", "-z", "--no-color", "--date-order", "--max-count=\(limit + 1)", "--format=\(bodyFormat)"]
    + matchArgs(query) + patternFlags(query) + filters + revisionArgs(query.scope) + ["--"] + pathspecs(query)
}

// Second pass over the hits: the matching lines of a content search or the matching files of a file search.
func buildMatchArgs(_ query: SearchQuery, hashes: [String]) -> [String] {
  let walk = ["log", "--no-walk=unsorted", "--no-color", "--no-ext-diff", "--format=%x01%H"]
  if query.mode == .file { return noQuotes + walk + ["--name-only"] + hashes + ["--"] + pathspecs(query) }
  return noQuotes + walk + ["-p", "-U0"] + matchArgs(query) + (query.matchCase ? [] : ["--regexp-ignore-case"]) + hashes + ["--"]
}

import Foundation

private let otherTitle = "Other changes"

// "Mira Kovac" becomes "Mira K."; a single word stays as it is.
public func shortName(of name: String) -> String {
  let parts = name.trimmingCharacters(in: .whitespacesAndNewlines).split(whereSeparator: \.isWhitespace).map(String.init)
  guard let first = parts.first else { return "" }
  guard parts.count > 1, let initial = parts.last?.unicodeScalars.first else { return first }
  return "\(first) \(String(initial).uppercased())."
}

private func line(_ commit: CommitWithBody, _ options: NotesOptions, withAuthor: Bool) -> [String] {
  let details = [options.hash ? "`\(shortHash(commit.record.hash))`" : "", withAuthor ? shortName(of: commit.record.authorName) : ""].filter { !$0.isEmpty }
  let text = "- \(commit.record.subject)\(details.isEmpty ? "" : " (\(details.joined(separator: ", ")))")"
  if !options.body || commit.body.isEmpty { return [text] }
  let rows = commit.body.components(separatedBy: "\n").filter { !$0.trimmingCharacters(in: .whitespaces).isEmpty }.map { "  \($0.trimmingCharacters(in: .whitespacesAndNewlines))" }
  return [text] + rows
}

private func section(_ title: String, _ commits: [CommitWithBody], _ options: NotesOptions, withAuthor: Bool) -> [String] {
  ["", "### \(title)", ""] + commits.flatMap { line($0, options, withAuthor: withAuthor) }
}

// Markdown for a range of commits. Merge commits only ever act as headings, never as lines.
public func buildReleaseNotes(_ data: NotesData, _ options: NotesOptions) -> NotesResult {
  let changes = data.commits.filter { $0.record.parents.count < 2 }
  var out = ["## \(data.from)...\(data.to)"]
  var pullRequests = 0
  switch options.group {
  case .pullRequest:
    let split = splitByPullRequest(data.commits)
    pullRequests = split.groups.count
    for group in split.groups {
      out += section(group.number.map { "\(group.title) (#\($0))" } ?? group.title, group.commits, options, withAuthor: options.author)
    }
    if !split.other.isEmpty { out += section(split.groups.isEmpty ? "Changes" : otherTitle, split.other, options, withAuthor: options.author) }
  case .author:
    var names: [String] = []
    var byName: [String: [CommitWithBody]] = [:]
    for commit in changes {
      if byName[commit.record.authorName] == nil { names.append(commit.record.authorName) }
      byName[commit.record.authorName, default: []].append(commit)
    }
    for name in names { out += section(name, byName[name] ?? [], options, withAuthor: false) }
  case .none:
    if !changes.isEmpty { out += [""] + changes.flatMap { line($0, options, withAuthor: options.author) } }
  }
  return NotesResult(
    markdown: out.joined(separator: "\n") + "\n", lines: out.count,
    summary: NotesSummary(commits: data.commits.count, changes: changes.count, pullRequests: pullRequests, authors: Set(changes.map(\.record.authorName)).count))
}

private func plural(_ count: Int, _ one: String, _ many: String? = nil) -> String { "\(count) \(count == 1 ? one : (many ?? one + "s"))" }

// The sentences under the options of the release notes dialog.
public func describeNotes(_ summary: NotesSummary, _ group: NotesGroup, truncated: Bool = false) -> [String] {
  let lead = "\(plural(summary.commits, "commit")) in the range."
  let by = "by \(plural(summary.authors, "author"))"
  var lines: [String]
  if group == .pullRequest {
    let second = "\(plural(summary.changes, "change")) in \(plural(summary.pullRequests, "pull request")) \(by)."
    let heads = summary.pullRequests
    let note = heads == 0 ? "" : " The \(plural(heads, "merge commit")) \(heads == 1 ? "becomes a heading" : "become headings")."
    lines = [lead, "\(second)\(note)"]
  } else {
    lines = [lead, "\(plural(summary.changes, "change")) \(by)."]
  }
  return truncated ? lines + ["Only the newest \(notesLimit) commits are included."] : lines
}

public enum NotesBlock: Equatable, Sendable {
  case title(String)
  case heading(String)
  case item(text: String, body: [String])
}

// Reads the Markdown that buildReleaseNotes writes: a title, headings and bullet lines with optional indented body lines.
public func parseNotes(_ markdown: String) -> [NotesBlock] {
  var blocks: [NotesBlock] = []
  for line in markdown.components(separatedBy: "\n") {
    if line.hasPrefix("### ") {
      blocks.append(.heading(String(line.dropFirst(4))))
    } else if line.hasPrefix("## ") {
      blocks.append(.title(String(line.dropFirst(3))))
    } else if line.hasPrefix("- ") {
      blocks.append(.item(text: String(line.dropFirst(2)), body: []))
    } else if line.hasPrefix("  "), case .item(let text, let body)? = blocks.last {
      blocks[blocks.count - 1] = .item(text: text, body: body + [line.trimmingCharacters(in: .whitespacesAndNewlines)])
    }
  }
  return blocks
}

public struct CodeSpan: Equatable, Sendable {
  public var text: String
  public var code: Bool
}

// Splits a line into plain text and `code` spans.
public func codeSpans(_ text: String) -> [CodeSpan] {
  var spans: [CodeSpan] = []
  var rest = text[...]
  while let open = rest.firstIndex(of: "`"), let close = rest[rest.index(after: open)...].firstIndex(of: "`") {
    if open > rest.startIndex { spans.append(CodeSpan(text: String(rest[..<open]), code: false)) }
    let inner = String(rest[rest.index(after: open)..<close])
    spans.append(CodeSpan(text: inner, code: true))
    rest = rest[rest.index(after: close)...]
  }
  if !rest.isEmpty { spans.append(CodeSpan(text: String(rest), code: false)) }
  return spans
}

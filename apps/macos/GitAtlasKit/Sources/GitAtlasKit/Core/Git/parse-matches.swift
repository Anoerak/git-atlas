import Foundation

private let maxFiles = 3
private let maxLine = 160
private let marker = "\u{01}"

private func clip(_ line: String) -> String {
  let trimmed = line.replacingOccurrences(of: #"\s+$"#, with: "", options: .regularExpression)
  return line.count > maxLine ? String(line.prefix(maxLine)) + "…" : trimmed
}

private func cleanPath(_ path: String) -> String {
  var text = path
  if let tab = text.firstIndex(of: "\t") { text = String(text[..<tab]) }
  if text.hasPrefix("a/") || text.hasPrefix("b/") { text = String(text.dropFirst(2)) }
  return text
}

// The same test git ran, applied to a line of the patch to find the first line that matched.
func lineTest(_ query: SearchQuery) -> (String) -> Bool {
  if query.regex {
    guard let pattern = try? NSRegularExpression(pattern: query.text, options: query.matchCase ? [] : [.caseInsensitive]) else { return { _ in false } }
    return { line in pattern.firstMatch(in: line, range: NSRange(line.startIndex..., in: line)) != nil }
  }
  let needle = query.matchCase ? query.text : query.text.lowercased()
  return { line in (query.matchCase ? line : line.lowercased()).contains(needle) }
}

// Reads `git log -p -U0 --format=%x01%H`: per commit, the first matching changed line of up to three files.
func parsePatchMatches(_ output: String, test: (String) -> Bool) -> [String: [SearchMatch]] {
  var found: [String: [SearchMatch]] = [:]
  var hash = ""
  var oldPath = ""
  var file: String?
  var inHeader = false
  for line in output.components(separatedBy: "\n") {
    if line.hasPrefix(marker) {
      hash = line.dropFirst().trimmingCharacters(in: .whitespacesAndNewlines)
      file = nil
      inHeader = false
    } else if line.hasPrefix("diff --git ") {
      inHeader = true
    } else if line.hasPrefix("@@") {
      inHeader = false
    } else if inHeader, line.hasPrefix("--- ") {
      oldPath = cleanPath(String(line.dropFirst(4)))
    } else if inHeader, line.hasPrefix("+++ ") {
      file = line.dropFirst(4).hasPrefix("/dev/null") ? oldPath : cleanPath(String(line.dropFirst(4)))
    } else if !inHeader, !hash.isEmpty, let path = file, let first = line.first, first == "+" || first == "-", test(String(line.dropFirst())) {
      let list = found[hash] ?? []
      if list.count < maxFiles, !list.contains(where: { $0.path == path }) { found[hash] = list + [SearchMatch(path: path, line: clip(line))] }
    }
  }
  return found
}

// Reads `git log --name-only --format=%x01%H`.
func parseNameMatches(_ output: String) -> [String: [SearchMatch]] {
  var found: [String: [SearchMatch]] = [:]
  var hash = ""
  for line in output.components(separatedBy: "\n") {
    if line.hasPrefix(marker) {
      hash = line.dropFirst().trimmingCharacters(in: .whitespacesAndNewlines)
    } else if !hash.isEmpty, !line.trimmingCharacters(in: .whitespaces).isEmpty {
      let list = found[hash] ?? []
      if list.count < maxFiles { found[hash] = list + [SearchMatch(path: line, line: nil)] }
    }
  }
  return found
}

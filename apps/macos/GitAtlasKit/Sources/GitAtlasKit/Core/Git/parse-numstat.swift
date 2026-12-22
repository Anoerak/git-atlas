import Foundation

struct LineStat: Equatable, Sendable {
  var additions: Int?
  var deletions: Int?
}

private func count(_ text: String) -> Int? { text == "-" ? nil : Int(text) }

// Output of `git diff --numstat -z`, keyed by the new path. A rename has an empty path and the two names as the next tokens.
func parseNumstat(_ output: String) -> [String: LineStat] {
  let tokens = output.components(separatedBy: "\0")
  var stats: [String: LineStat] = [:]
  var i = 0
  while i < tokens.count {
    let parts = tokens[i].components(separatedBy: "\t")
    if parts.count >= 3 {
      let inline = parts.dropFirst(2).joined(separator: "\t")
      var path = inline
      if inline.isEmpty {
        i += 2
        path = i < tokens.count ? tokens[i] : ""
      }
      stats[path] = LineStat(additions: count(parts[0]), deletions: count(parts[1]))
    }
    i += 1
  }
  return stats
}

func withStats(_ files: [FileChange], _ stats: [String: LineStat]) -> [FileChange] {
  files.map { file in
    guard let stat = stats[file.path] else { return file }
    var next = file
    next.additions = stat.additions
    next.deletions = stat.deletions
    return next
  }
}

private let knownStatus: Set<Character> = ["M", "A", "D", "R", "C", "T"]

// Output of `git diff --name-status -z`. A rename or copy lists the old path, then the new one.
func parseNameStatus(_ output: String) -> [FileChange] {
  let tokens = output.components(separatedBy: "\0")
  var files: [FileChange] = []
  var i = 0
  while i < tokens.count {
    defer { i += 1 }
    guard let code = tokens[i].first, knownStatus.contains(code), let status = ChangeStatus(rawValue: String(code)) else { continue }
    let isMove = code == "R" || code == "C"
    i += 1
    let first = i < tokens.count ? tokens[i] : ""
    var path = first
    if isMove {
      i += 1
      path = i < tokens.count ? tokens[i] : ""
    }
    files.append(FileChange(path: path, oldPath: isMove ? first : nil, status: status, additions: nil, deletions: nil))
  }
  return files
}

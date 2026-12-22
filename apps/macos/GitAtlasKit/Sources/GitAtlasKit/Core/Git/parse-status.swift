import Foundation

struct ParsedStatus: Equatable, Sendable {
  var branch: String?
  var upstream: String?
  var headHash: String?
  var ahead = 0
  var behind = 0
  var staged: [FileChange] = []
  var changed: [FileChange] = []
  var untracked: [FileChange] = []
  var conflicted: [FileChange] = []
}

private func change(_ status: ChangeStatus, _ path: String, _ oldPath: String? = nil) -> FileChange {
  FileChange(path: path, oldPath: oldPath, status: status, additions: nil, deletions: nil)
}

private func letter(_ code: Character?) -> ChangeStatus? {
  guard let code, "MADRCT".contains(code) else { return nil }
  return ChangeStatus(rawValue: String(code))
}

private func applyHeader(_ result: inout ParsedStatus, _ line: String) {
  let parts = line.components(separatedBy: " ")
  guard parts.count >= 2 else { return }
  let value = parts.dropFirst(2).joined(separator: " ")
  switch parts[1] {
  case "branch.oid": result.headHash = value == "(initial)" ? nil : value
  case "branch.head": result.branch = value == "(detached)" ? nil : value
  case "branch.upstream": result.upstream = value
  case "branch.ab":
    let match = value.firstMatch(of: /\+(\d+) -(\d+)/)
    result.ahead = Int(match?.1 ?? "") ?? 0
    result.behind = Int(match?.2 ?? "") ?? 0
  default: break
  }
}

private func addEntry(_ result: inout ParsedStatus, _ xy: String, _ path: String, _ oldPath: String?) {
  if let index = letter(xy.first) { result.staged.append(change(index, path, oldPath)) }
  if let tree = letter(xy.dropFirst().first) { result.changed.append(change(tree, path, oldPath)) }
}

// Output of `git status --porcelain=v2 -z --branch --untracked-files=all`.
func parseStatus(_ output: String) -> ParsedStatus {
  var result = ParsedStatus()
  let records = output.components(separatedBy: "\0")
  var i = 0
  while i < records.count {
    let record = records[i]
    let fields = record.components(separatedBy: " ")
    if record.hasPrefix("# ") { applyHeader(&result, record) }
    else if record.hasPrefix("1 ") { addEntry(&result, fields.count > 1 ? fields[1] : "", fields.dropFirst(8).joined(separator: " "), nil) }
    else if record.hasPrefix("2 ") {
      i += 1
      addEntry(&result, fields.count > 1 ? fields[1] : "", fields.dropFirst(9).joined(separator: " "), i < records.count ? records[i] : nil)
    } else if record.hasPrefix("u ") { result.conflicted.append(change(.X, fields.dropFirst(10).joined(separator: " "))) }
    else if record.hasPrefix("? ") { result.untracked.append(change(.U, String(record.dropFirst(2)))) }
    i += 1
  }
  return result
}

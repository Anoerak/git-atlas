import Foundation

let bodyFormat = ["%H", "%P", "%an", "%ae", "%at", "%s", "%b"].joined(separator: "%x1f")

// Output of `git log -z --format=bodyFormat`. The body may hold the separator, so it takes the rest.
func parseLogWithBody(_ output: String) -> [CommitWithBody] {
  output.components(separatedBy: "\0").compactMap { record in
    if record.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return nil }
    let fields = (record.hasPrefix("\n") ? String(record.dropFirst()) : record).components(separatedBy: fieldSeparator)
    guard let base = toRecord(fields) else { return nil }
    let body = fields.count > 6 ? fields[6...].joined(separator: fieldSeparator).trimmingCharacters(in: .whitespacesAndNewlines) : ""
    return CommitWithBody(record: base, body: body)
  }
}

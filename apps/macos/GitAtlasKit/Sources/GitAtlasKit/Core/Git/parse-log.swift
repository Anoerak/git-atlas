import Foundation

let fieldSeparator = "\u{1f}"
let logFormat = ["%H", "%P", "%an", "%ae", "%at", "%s"].joined(separator: "%x1f")

func toRecord(_ fields: [String]) -> CommitRecord? {
  guard fields.count >= 2, !fields[0].isEmpty else { return nil }
  func field(_ i: Int) -> String { i < fields.count ? fields[i] : "" }
  let parents = fields[1] == "" ? [] : fields[1].components(separatedBy: " ")
  return CommitRecord(hash: fields[0], parents: parents, authorName: field(2), authorEmail: field(3), authorTime: Int(field(4)) ?? 0, subject: field(5))
}

// Output of `git log -z --format=logFormat`: records split on NUL, fields on the unit separator.
func parseLog(_ output: String) -> [CommitRecord] {
  output.components(separatedBy: "\0").compactMap { record in
    if record.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return nil }
    return toRecord((record.hasPrefix("\n") ? String(record.dropFirst()) : record).components(separatedBy: fieldSeparator))
  }
}

let detailFormat = ["%H", "%P", "%an", "%ae", "%at", "%s", "%cn", "%ct", "%b"].joined(separator: "%x1f")

// Output of `git log -1 -z --format=detailFormat`. The body may hold the separator, so it takes the rest.
func parseDetail(_ output: String) -> CommitDetail? {
  let text = output.hasSuffix("\0") ? String(output.dropLast()) : output
  let fields = text.components(separatedBy: fieldSeparator)
  guard let base = toRecord(fields) else { return nil }
  func field(_ i: Int) -> String { i < fields.count ? fields[i] : "" }
  let body = fields.count > 8 ? fields[8...].joined(separator: fieldSeparator).trimmingCharacters(in: .whitespacesAndNewlines) : ""
  return CommitDetail(
    hash: base.hash, parents: base.parents, authorName: base.authorName, authorEmail: base.authorEmail, authorTime: base.authorTime,
    subject: base.subject, committerName: field(6), committerTime: Int(field(7)) ?? 0, body: body)
}

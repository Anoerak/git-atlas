import Foundation

// The new HEAD, the selector (with the time as unix seconds) and the subject git wrote.
let reflogFormat = "%H%x1f%gd%x1f%gs"

struct RawReflogEntry: Equatable {
  var hash: String
  var time: Int
  var subject: String
}

private let rebaseStepPattern = try! NSRegularExpression(pattern: #"^(?:rebase|pull)[^:(]*\((\w+)\)"#)
private let checkoutMovePattern = try! NSRegularExpression(pattern: #"^checkout: moving from (\S+) to (\S+)$"#)
private let returningToPattern = try! NSRegularExpression(pattern: #"returning to refs/heads/(.+)$"#)
private let selectorTime = try! NSRegularExpression(pattern: #"@\{(\d+)\}$"#)
private let fullHash = try! NSRegularExpression(pattern: "^[0-9a-f]{40}$")

private func groups(_ regex: NSRegularExpression, _ text: String) -> [String]? {
  let range = NSRange(text.startIndex..., in: text)
  guard let match = regex.firstMatch(in: text, range: range) else { return nil }
  return (1..<match.numberOfRanges).compactMap { Range(match.range(at: $0), in: text).map { String(text[$0]) } }
}

func parseReflog(_ text: String) -> [RawReflogEntry] {
  text.components(separatedBy: "\n").compactMap { line in
    let parts = line.components(separatedBy: "\u{1f}")
    guard parts.count >= 3, !parts[0].isEmpty else { return nil }
    return RawReflogEntry(hash: parts[0], time: groups(selectorTime, parts[1]).flatMap { Int($0[0]) } ?? 0, subject: parts[2])
  }
}

// start, pick, continue, finish, abort and the like; nil when the entry is not part of a rebase.
func rebaseStep(_ subject: String) -> String? { groups(rebaseStepPattern, subject)?.first }

// The two sides of "checkout: moving from A to B"; a side is a full hash when HEAD was detached there.
func checkoutMove(_ subject: String) -> (from: String, to: String)? {
  guard let sides = groups(checkoutMovePattern, subject), sides.count == 2 else { return nil }
  return (sides[0], sides[1])
}

func returningTo(_ subject: String) -> String? { groups(returningToPattern, subject)?.first }

public func isFullHash(_ name: String) -> Bool { fullHash.firstMatch(in: name, range: NSRange(name.startIndex..., in: name)) != nil }

func classifyReflog(_ subject: String) -> ReflogKind {
  if rebaseStep(subject) != nil { return .rebase }
  if subject.hasPrefix("commit (amend)") { return .amend }
  if subject.hasPrefix("commit (merge)") || subject.hasPrefix("merge ") { return .merge }
  if subject.hasPrefix("commit") { return .commit }
  if subject.hasPrefix("checkout: moving from") { return .checkout }
  if subject.hasPrefix("pull") { return .pull }
  if subject.hasPrefix("reset:") { return .reset }
  if subject.hasPrefix("cherry-pick") { return .cherryPick }
  if subject.hasPrefix("revert") { return .revert }
  return .other
}

private func branchOf(_ name: String) -> String? { isFullHash(name) ? nil : name }

// Walks from the newest entry back, following the branch switches, to tell which branch each entry moved.
private func branchesOf(_ raw: [RawReflogEntry], current: String?) -> [String?] {
  var branches: [String?] = []
  var context = current
  var rebased: String?
  for entry in raw {
    let step = rebaseStep(entry.subject)
    if let move = checkoutMove(entry.subject) {
      branches.append(context)
      context = branchOf(move.from)
    } else if step == "finish" || step == "abort" {
      rebased = returningTo(entry.subject) ?? context
      branches.append(rebased)
      context = nil
    } else if step == "start" {
      branches.append(nil)
      context = rebased
      rebased = nil
    } else {
      branches.append(step != nil ? nil : context)
    }
  }
  return branches
}

func readReflogEntries(_ text: String, current: String?) -> [ReflogEntry] {
  let raw = parseReflog(text)
  let branches = branchesOf(raw, current: current)
  let head = raw.first?.hash
  return raw.enumerated().map { index, entry in
    let branch = branches[index]
    return ReflogEntry(hash: entry.hash, time: entry.time, subject: entry.subject, kind: classifyReflog(entry.subject), branch: branch,
                       restorable: current != nil && branch == current && entry.hash != head)
  }
}

// The reflog subject without the words the kind label already says.
func reflogEntryText(_ kind: ReflogKind, _ subject: String) -> String {
  if kind == .checkout {
    guard let move = checkoutMove(subject) else { return subject }
    return "\(shortName(move.from)) → \(shortName(move.to))"
  }
  if kind == .rebase, let parts = groups(try! NSRegularExpression(pattern: #"^[^(]*\((\w+)\): ?(.*)$"#), subject), parts.count == 2 { return "\(parts[0]): \(parts[1])" }
  if kind == .merge && subject.hasPrefix("merge ") { return String(subject.dropFirst("merge ".count)) }
  if let colon = subject.firstIndex(of: ":") {
    var rest = subject[subject.index(after: colon)...]
    if rest.hasPrefix(" ") { rest = rest.dropFirst() }
    return String(rest)
  }
  return subject
}

private func shortName(_ name: String) -> String { isFullHash(name) ? String(name.prefix(7)) : name }

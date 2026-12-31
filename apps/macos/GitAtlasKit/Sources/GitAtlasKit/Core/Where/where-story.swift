import Foundation

private let minute = 60
private let hour = 3600
private let day = 86400
private enum Unit { case minute, hour, day, week, month, year }

private let units: [(limit: Int, size: Int, name: Unit)] = [
  (hour, minute, .minute), (day, hour, .hour), (7 * day, day, .day), (30 * day, 7 * day, .week), (365 * day, 30 * day, .month), (Int.max, 365 * day, .year),
]

// "3 days ago", as the extension words it; `now` is in epoch seconds.
func relativeTime(_ epoch: Int, now: Int) -> String {
  let elapsed = max(0, now - epoch)
  if elapsed < minute { return String(localized: "just now", bundle: .module) }
  let unit = units.first { elapsed < $0.limit }!
  let amount = Int((Double(elapsed) / Double(unit.size)).rounded())
  return switch unit.name {
  case .minute: String(localized: "\(amount) minutes ago", bundle: .module)
  case .hour: String(localized: "\(amount) hours ago", bundle: .module)
  case .day: String(localized: "\(amount) days ago", bundle: .module)
  case .week: String(localized: "\(amount) weeks ago", bundle: .module)
  case .month: String(localized: "\(amount) months ago", bundle: .module)
  case .year: String(localized: "\(amount) years ago", bundle: .module)
  }
}

private func pullRequestNumber(_ subject: String) -> Int? {
  guard let match = subject.firstMatch(of: #/(?:^Merge pull request #|\(#)(\d+)/#) else { return nil }
  return Int(match.1)
}

private func mergedBranch(_ subject: String) -> String? {
  subject.firstMatch(of: #/^Merge (?:remote-tracking )?branch '([^']+)'/#).map { String($0.1) }
}

private func info(_ item: WhereCommit, _ now: Int) -> String {
  "\(shortHash(item.hash)) · \(shortName(of: item.author)) · \(relativeTime(item.time, now: now))"
}

private func withSubject(_ item: WhereCommit, _ now: Int) -> String {
  "\(shortHash(item.hash)) \(item.subject) · \(shortName(of: item.author)) · \(relativeTime(item.time, now: now))"
}

private func releaseStep(_ facts: WhereFacts, _ now: Int) -> WhereStep {
  if let first = facts.tags.first {
    return WhereStep(strong: String(localized: "First released in \(first.name)", bundle: .module), rest: "", chip: nil, detail: String(localized: "Tagged \(relativeTime(first.time, now: now))", bundle: .module), pending: false)
  }
  guard let latest = facts.latestTag else {
    return WhereStep(strong: String(localized: "Not in a release yet", bundle: .module), rest: "", chip: nil, detail: String(localized: "This repository has no tags.", bundle: .module), pending: true)
  }
  let cut = String(localized: "The latest tag, \(latest.name), was cut \(relativeTime(latest.time, now: now))", bundle: .module)
  let detail =
    if facts.inBase, let base = facts.base { String(localized: "\(cut), before this was merged. The next release from \(base) will include it.", bundle: .module) }
    else { String(localized: "\(cut). This commit is not in \(facts.base ?? "the main branch") yet, so no release from there has it.", bundle: .module) }
  return WhereStep(strong: String(localized: "Not in a release yet", bundle: .module), rest: "", chip: nil, detail: detail, pending: true)
}

private func steps(_ facts: WhereFacts, _ now: Int) -> [WhereStep] {
  var list: [WhereStep] = []
  if facts.direct, let base = facts.base {
    list.append(WhereStep(strong: String(localized: "Committed", bundle: .module), rest: " " + String(localized: "where.on", defaultValue: "on", bundle: .module), chip: base, detail: info(facts.commit, now), pending: false))
  } else {
    list.append(WhereStep(strong: String(localized: "Written", bundle: .module), rest: facts.writtenOn == nil ? "" : " " + String(localized: "where.on", defaultValue: "on", bundle: .module), chip: facts.writtenOn, detail: info(facts.commit, now), pending: false))
  }
  if let merge = facts.merge, let base = facts.base {
    let number = pullRequestNumber(merge.subject)
    list.append(WhereStep(strong: String(localized: "Merged into \(base)", bundle: .module), rest: number.map { " " + String(localized: "by pull request #\(String($0))", bundle: .module) } ?? "", chip: nil, detail: withSubject(merge, now), pending: false))
  }
  for reach in facts.reached {
    let merged = mergedBranch(reach.via.subject)
    list.append(
      WhereStep(strong: String(localized: "Reached \(reach.branch)", bundle: .module), rest: merged.map { " " + String(localized: "when \($0) was merged in", bundle: .module) } ?? "", chip: nil, detail: withSubject(reach.via, now), pending: false))
  }
  list.append(releaseStep(facts, now))
  return list
}

private func names(_ branches: [String]) -> String {
  branches.isEmpty ? String(localized: "where.none", defaultValue: "none", bundle: .module) : branches.joined(separator: ", ")
}

private func plain(_ step: WhereStep) -> String {
  "\(step.strong)\(step.rest)\(step.chip.map { " \($0)" } ?? ""): \(step.detail)"
}

// The story of a commit, step by step, and the same story as plain text; `now` is in epoch seconds.
public func buildWhere(_ facts: WhereFacts, now: Int) -> WhereData {
  let commit = facts.commit
  let list = steps(facts, now)
  let number = pullRequestNumber(facts.merge?.subject ?? "") ?? pullRequestNumber(commit.subject)
  let text = [
    [String(localized: "Where did \(shortHash(commit.hash)) go?", bundle: .module), "\(commit.subject) (\(shortName(of: commit.author)), \(relativeTime(commit.time, now: now)))", ""],
    list.map(plain),
    ["", String(localized: "Branches that have it: \(names(facts.have))", bundle: .module), String(localized: "Branches that do not: \(names(facts.missing))", bundle: .module)],
  ].flatMap { $0 }.joined(separator: "\n")
  return WhereData(
    hash: commit.hash, subject: commit.subject, author: commit.author, time: commit.time,
    stats: WhereStats(branches: facts.have.count, tags: facts.tags.count, pullRequest: number), steps: list, have: facts.have, missing: facts.missing, text: text)
}

import Foundation

private let minute = 60
private let hour = 3600
private let day = 86400
private let units: [(limit: Int, size: Int, name: String)] = [
  (hour, minute, "minute"), (day, hour, "hour"), (7 * day, day, "day"), (30 * day, 7 * day, "week"), (365 * day, 30 * day, "month"), (Int.max, 365 * day, "year"),
]

// "3 days ago", as the extension words it; `now` is in epoch seconds.
func relativeTime(_ epoch: Int, now: Int) -> String {
  let elapsed = max(0, now - epoch)
  if elapsed < minute { return "just now" }
  let unit = units.first { elapsed < $0.limit }!
  let amount = Int((Double(elapsed) / Double(unit.size)).rounded())
  return "\(amount) \(unit.name)\(amount == 1 ? "" : "s") ago"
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
    return WhereStep(strong: "First released in \(first.name)", rest: "", chip: nil, detail: "Tagged \(relativeTime(first.time, now: now))", pending: false)
  }
  guard let latest = facts.latestTag else {
    return WhereStep(strong: "Not in a release yet", rest: "", chip: nil, detail: "This repository has no tags.", pending: true)
  }
  let cut = "The latest tag, \(latest.name), was cut \(relativeTime(latest.time, now: now))"
  let detail =
    if facts.inBase, let base = facts.base { "\(cut), before this was merged. The next release from \(base) will include it." }
    else { "\(cut). This commit is not in \(facts.base ?? "the main branch") yet, so no release from there has it." }
  return WhereStep(strong: "Not in a release yet", rest: "", chip: nil, detail: detail, pending: true)
}

private func steps(_ facts: WhereFacts, _ now: Int) -> [WhereStep] {
  var list: [WhereStep] = []
  if facts.direct, let base = facts.base {
    list.append(WhereStep(strong: "Committed", rest: " on", chip: base, detail: info(facts.commit, now), pending: false))
  } else {
    list.append(WhereStep(strong: "Written", rest: facts.writtenOn == nil ? "" : " on", chip: facts.writtenOn, detail: info(facts.commit, now), pending: false))
  }
  if let merge = facts.merge, let base = facts.base {
    let number = pullRequestNumber(merge.subject)
    list.append(WhereStep(strong: "Merged into \(base)", rest: number.map { " by pull request #\($0)" } ?? "", chip: nil, detail: withSubject(merge, now), pending: false))
  }
  for reach in facts.reached {
    let merged = mergedBranch(reach.via.subject)
    list.append(
      WhereStep(strong: "Reached \(reach.branch)", rest: merged.map { " when \($0) was merged in" } ?? "", chip: nil, detail: withSubject(reach.via, now), pending: false))
  }
  list.append(releaseStep(facts, now))
  return list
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
    ["Where did \(shortHash(commit.hash)) go?", "\(commit.subject) (\(shortName(of: commit.author)), \(relativeTime(commit.time, now: now)))", ""],
    list.map(plain),
    ["", "Branches that have it: \(facts.have.isEmpty ? "none" : facts.have.joined(separator: ", "))", "Branches that do not: \(facts.missing.isEmpty ? "none" : facts.missing.joined(separator: ", "))"],
  ].flatMap { $0 }.joined(separator: "\n")
  return WhereData(
    hash: commit.hash, subject: commit.subject, author: commit.author, time: commit.time,
    stats: WhereStats(branches: facts.have.count, tags: facts.tags.count, pullRequest: number), steps: list, have: facts.have, missing: facts.missing, text: text)
}

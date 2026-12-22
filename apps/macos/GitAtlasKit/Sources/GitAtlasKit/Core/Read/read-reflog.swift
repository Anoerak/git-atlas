import Foundation

// Where HEAD has been, newest first, and what undoing the newest move would do. A repository without commits has no reflog.
public func readReflog(_ git: GitRunner) async -> ReflogData {
  async let text = git.probe(["reflog", "show", "--date=unix", "--format=\(reflogFormat)", "--max-count=\(reflogLimit)", "HEAD", "--"])
  async let name = git.probe(["symbolic-ref", "--short", "-q", "HEAD"])
  let branch = await name?.trimmingCharacters(in: .whitespacesAndNewlines)
  let current = (branch?.isEmpty ?? true) ? nil : branch
  let entries = readReflogEntries(await text ?? "", current: current)
  let outcome = planUndo(entries)
  return ReflogData(branch: current, entries: entries, undo: outcome.plan, undoReason: outcome.reason)
}

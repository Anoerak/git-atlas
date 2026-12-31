import Foundation

public enum Tone: String, Sendable { case neutral, warn, squash, reword }

public struct SummaryTag: Equatable, Sendable {
  public var icon: String
  public var tone: Tone
  public var text: String
}

public func headline(_ summary: PlanSummary) -> String {
  summary.result == summary.total ? commitsText(summary.total) : String(localized: "\(commitsText(summary.total)) become \(summary.result)", bundle: .module)
}

// The first step the check says would stop the rebase, as a sentence.
public func stopText(_ check: RebaseCheck?, steps: [PlanStep], index: CommitIndex) -> String? {
  guard let stopped = check?.steps.first(where: { $0.state == .conflict }) else { return nil }
  let last = steps.last { $0.action != .drop }
  let place = last?.hash == stopped.hash ? String(localized: "the last commit", bundle: .module) : (index[stopped.hash]?.subject ?? String(stopped.hash.prefix(7)))
  let files = stopped.files.prefix(2).joined(separator: ", ")
  if files.isEmpty { return String(localized: "Would stop at \(place)", bundle: .module) }
  let named = stopped.files.count > 2 ? "\(files) \(andMoreText(stopped.files.count - 2))" : files
  return String(localized: "Would stop at \(place): \(named)", bundle: .module)
}

public struct SummaryInput: Sendable {
  public var summary: PlanSummary
  public var check: RebaseCheck?
  public var checking: Bool
  public var steps: [PlanStep]
  public var index: CommitIndex
  public var pushed: Int
  public var upstream: String?
  public var edited: Bool
  public init(summary: PlanSummary, check: RebaseCheck?, checking: Bool, steps: [PlanStep], index: CommitIndex, pushed: Int, upstream: String?, edited: Bool) {
    self.summary = summary; self.check = check; self.checking = checking; self.steps = steps; self.index = index
    self.pushed = pushed; self.upstream = upstream; self.edited = edited
  }
}

public func summaryTags(_ input: SummaryInput) -> [SummaryTag] {
  let summary = input.summary
  var tags: [SummaryTag] = []
  if summary.squashed > 0 { tags.append(SummaryTag(icon: "merge", tone: .squash, text: String(localized: "\(summary.squashed) squashed", bundle: .module))) }
  if summary.reworded > 0 { tags.append(SummaryTag(icon: "edit", tone: .reword, text: String(localized: "\(summary.reworded) reworded", bundle: .module))) }
  if summary.dropped > 0 { tags.append(SummaryTag(icon: "trash", tone: .neutral, text: String(localized: "\(summary.dropped) dropped", bundle: .module))) }
  if summary.edits > 0 { tags.append(SummaryTag(icon: "file", tone: .neutral, text: String(localized: "\(summary.edits) stops to edit", bundle: .module))) }
  if !input.edited { tags.append(SummaryTag(icon: "check", tone: .neutral, text: String(localized: "No change to the plan yet", bundle: .module))) }
  if let stop = stopText(input.check, steps: input.steps, index: input.index) {
    tags.append(SummaryTag(icon: "warn", tone: .warn, text: stop))
  } else if input.checking {
    tags.append(SummaryTag(icon: "sync", tone: .neutral, text: String(localized: "Checking for conflicts", bundle: .module)))
  } else if let check = input.check, !check.supported {
    tags.append(SummaryTag(icon: "warn", tone: .neutral, text: String(localized: "This version of git cannot check for conflicts", bundle: .module)))
  } else if let error = input.check?.error {
    tags.append(SummaryTag(icon: "warn", tone: .warn, text: error))
  } else if input.check != nil {
    tags.append(SummaryTag(icon: "check", tone: .neutral, text: String(localized: "No conflicts expected", bundle: .module)))
  }
  if input.pushed > 0, input.upstream != nil { tags.append(SummaryTag(icon: "cloud", tone: .neutral, text: String(localized: "\(input.pushed) are already on origin", bundle: .module))) }
  return tags
}

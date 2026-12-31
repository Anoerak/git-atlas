import Foundation
import Testing
@testable import GitAtlasKit

// tools/dump-rebase.mts: the extension's own rebase code on fixed commits and edits.
private enum RebaseDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-rebase.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/rebase/plan.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()
}

private func commit(_ json: JSON) -> RebaseCommit {
  RebaseCommit(
    hash: json["hash"].string ?? "", subject: json["subject"].string ?? "", body: json["body"].string ?? "", authorName: "Ada", authorEmail: "ada@example.com",
    authorTime: 1, avatar: "", kind: RebaseKind(rawValue: json["kind"].string ?? "pick") ?? .pick, pushed: false, files: 1, additions: 1, deletions: 0, badges: [])
}

private func apply(_ ops: [JSON], to start: RebasePlan) -> RebasePlan {
  var plan = start
  for op in ops {
    let parts = op.array
    let kind = parts[0].string ?? "", hash = parts[1].string ?? "", value = parts[2].string
    switch kind {
    case "action": plan = plan.setting(RebaseAction(rawValue: value ?? "") ?? .pick, for: hash)
    case "message": plan = plan.setting(message: value, for: hash)
    default: plan = plan.moving(hash, before: value)
    }
  }
  return plan
}

private func text(_ value: String?) -> JSON { value.map(JSON.string) ?? .null }
private func number(_ value: Int) -> JSON { .number(Double(value)) }

private func row(_ row: RowModel) -> JSON {
  .object([
    "hash": .string(row.hash), "kind": .string(row.kind.rawValue), "action": text(row.action?.rawValue), "subject": .string(row.subject), "edited": .bool(row.edited),
    "note": text(row.note), "warn": .bool(row.warn), "status": .string(row.status.rawValue), "joinUp": .bool(row.joinUp), "joinDown": .bool(row.joinDown),
  ])
}

private func ours(_ plan: RebasePlan, _ index: CommitIndex, dir: String, edited: Bool) -> JSON {
  let steps = plan.steps(index)
  let todo = buildTodo(steps, dir: dir, git: "/usr/bin/git")
  let summary = plan.summary(index)
  return .object([
    "order": .array(plan.order.map(JSON.string)),
    "actions": .object(plan.actions.mapValues { .string($0.rawValue) }),
    "messages": .object(plan.messages.mapValues(JSON.string)),
    "steps": .array(steps.map { .object(["hash": .string($0.hash), "action": .string($0.action.rawValue), "message": text($0.message)]) }),
    "groups": .array(plan.groups(index).map { .object(["head": .string($0.head), "action": .string($0.action.rawValue), "members": .array($0.members.map(JSON.string)), "message": text($0.message)]) }),
    "problem": text(plan.problem(index)),
    "summary": .object(["total": number(summary.total), "result": number(summary.result), "squashed": number(summary.squashed), "reworded": number(summary.reworded), "dropped": number(summary.dropped), "edits": number(summary.edits)]),
    "todo": .object(["text": .string(todo.text), "files": .array(todo.files.map { .object(["name": .string($0.name), "text": .string($0.text)]) })]),
    "rows": .array(plan.rows(index, check: nil, ontoLabel: "main").map(row)),
    "headline": .string(headline(summary)),
    "tags": .array(summaryTags(SummaryInput(summary: summary, check: nil, checking: false, steps: steps, index: index, pushed: 0, upstream: nil, edited: edited)).map {
      .object(["icon": .string($0.icon), "tone": .string($0.tone.rawValue), "text": .string($0.text)])
    }),
  ])
}

@Suite(.callsNode)
struct RebaseParityTests {
  @Test(.enabled(if: RebaseDump.available, "node or the extension is not available")) func everyScenarioPlansAndWritesItsTodoLikeTheExtension() throws {
    let dump = RebaseDump.result
    let commits = dump["commits"].array.map(commit)
    let index = indexCommits(commits)
    let scenarios = dump["scenarios"].array
    #expect(scenarios.count >= 10)
    for scenario in scenarios {
      let name = scenario["name"].string ?? "?"
      let start = RebasePlan(commits: commits, autoSquash: scenario["autoSquash"] == .bool(true))
      let plan = apply(scenario["ops"].array, to: start)
      let mine = ours(plan, index, dir: scenario["dir"].string ?? "", edited: plan != start)
      let theirs = scenario["result"]
      for key in ["order", "actions", "messages", "steps", "groups", "problem", "summary", "todo", "rows", "headline", "tags"] {
        #expect(mine[key] == theirs[key], "\(name): \(key) differs: ours \(mine[key]) theirs \(theirs[key])")
      }
    }
  }

  @Test func theDefaultsAreWhatTheEditorStartsFrom() {
    let commits = [
      RebaseCommit(hash: "b", subject: "second", body: "", authorName: "", authorEmail: "", authorTime: 0, avatar: "", kind: .pick, pushed: false, files: 0, additions: 0, deletions: 0, badges: []),
      RebaseCommit(hash: "a", subject: "first", body: "", authorName: "", authorEmail: "", authorTime: 0, avatar: "", kind: .merge, pushed: false, files: 0, additions: 0, deletions: 0, badges: []),
    ]
    let plan = RebasePlan(commits: commits, autoSquash: false)
    #expect(plan.actions == ["b": .pick])
    #expect(plan.replayOrder == ["b"])
  }

  @Test func theMessageSplitsAndComposesBack() {
    #expect(splitMessage("Subject\n\nBody line\nmore\n") == MessageParts(subject: "Subject", description: "Body line\nmore"))
    #expect(composeMessage(MessageParts(subject: "  ", description: "Only a body"), fallbackSubject: "Old") == "Old\n\nOnly a body")
    #expect(composeMessage(MessageParts(subject: "New", description: ""), fallbackSubject: "Old") == "New")
  }
}

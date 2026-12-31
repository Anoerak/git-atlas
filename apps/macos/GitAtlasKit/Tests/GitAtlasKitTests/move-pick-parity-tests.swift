import Foundation
import Testing
@testable import GitAtlasKit

private func decode<T: Decodable>(_ type: T.Type, _ value: Any) throws -> T {
  try JSONDecoder().decode(type, from: JSONSerialization.data(withJSONObject: value, options: .fragmentsAllowed))
}

private nonisolated(unsafe) let hashes = ("1111111aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "2222222bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")

private func movePlan(_ kind: String, current: Bool = false, adds: Int = 0, leaves: Int = 0, upstream: Bool = false, upstreamAtFrom: Bool = true) -> [String: Any] {
  [
    "branch": "feature/x", "current": current, "from": hashes.0, "to": hashes.1, "subject": "Add the limiter", "kind": kind,
    "adds": [] as [Any], "addCount": adds, "leaves": [] as [Any], "leaveCount": leaves,
    "upstream": upstream ? ["name": "origin/feature/x", "hash": upstreamAtFrom ? hashes.0 : hashes.1] : NSNull(), "uncommitted": 0,
  ]
}

private nonisolated(unsafe) let movePlans: [[String: Any]] = [
  movePlan("forward", adds: 3, upstream: true), movePlan("forward", current: true, adds: 1), movePlan("forward", adds: 2, upstream: true, upstreamAtFrom: false),
  movePlan("back", leaves: 1), movePlan("back", current: true, leaves: 4, upstream: true), movePlan("diverged", adds: 2, leaves: 1), movePlan("same"),
]

private func call(_ module: String, _ function: String, _ args: [Any]) throws -> Any? { try extensionCall(module, function, args) }

@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension next to this project"))
struct MovePickParityTests {
  @Test func theMoveDialogsWordsMatchTheExtension() throws {
    for raw in movePlans {
      let plan = try decode(MovePlan.self, raw)
      let name = "\(plan.kind) current=\(plan.current)"
      #expect(try call("core/tree/move-text.ts", "moveTitle", [raw]) as? String == moveTitle(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "isForward", [raw]) as? Bool == isForward(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "isBlocked", [raw]) as? Bool == isBlocked(plan), "\(name)")
      let head = try #require(try call("core/tree/move-text.ts", "headline", [raw]) as? [String: String])
      let ours = moveHeadline(plan)
      #expect(head["text"] == ours.text && head["note"] == ours.note && (head["tone"] == "ok") == ours.ok, "\(name)")
      #expect(try call("core/tree/move-text.ts", "checkoutRow", [raw]) as? String == moveCheckoutRow(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "upstreamRow", [raw]) as? String == moveUpstreamRow(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "listHeading", [raw]) as? String == moveListHeading(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "oldPositionNote", [raw]) as? String == moveOldPositionNote(plan), "\(name)")
      #expect(try call("core/tree/move-text.ts", "confirmLabel", [raw]) as? String == moveConfirmLabel(plan), "\(name)")
    }
  }

  private func pickPlan(current: Bool = false, merge: Bool = false) -> [String: Any] {
    [
      "supported": true, "conflicts": [] as [Any], "error": NSNull(), "tree": NSNull(), "hash": hashes.0, "subject": "Add the limiter", "message": "Add the limiter\n\nBody.\n",
      "merge": merge, "target": "release/1.2", "targetTip": hashes.1, "current": current, "alreadyHas": false, "empty": false, "files": [] as [Any], "note": NSNull(), "uncommitted": 0,
    ]
  }

  @Test func thePickDialogsWordsMatchTheExtension() throws {
    for raw in [pickPlan(), pickPlan(current: true)] {
      let plan = try decode(PickPlan.self, raw)
      #expect(try call("core/tree/pick-text.ts", "pickTitle", [raw]) as? String == pickTitle(plan))
      #expect(try call("core/tree/pick-text.ts", "confirmLabel", [raw]) as? String == pickConfirmLabel(plan))
      for remote in [nil, "origin/release/1.2"] {
        #expect(try call("core/tree/pick-text.ts", "advanceText", [raw, remote as Any]) as? String == advanceText(plan, remote: remote))
      }
    }
    for count in [0, 1, 2, 9] {
      #expect(try call("core/tree/pick-text.ts", "conflictHeading", [count]) as? String == conflictHeading(count))
      #expect(try call("core/tree/pick-text.ts", "stayHint", [count]) as? String == stayHint(count))
      #expect(try call("core/tree/pick-text.ts", "checkoutHint", [count]) as? String == checkoutHint(count))
    }
    #expect(try call("core/tree/pick-text.ts", "conflictExplain", ["release/1.2"]) as? String == conflictExplain("release/1.2"))
    for record in [true, false] {
      for message in ["Add the limiter\n\nBody.\n", "One line", "Trailing  \n\n\n"] {
        #expect(try call("core/tree/pick-text.ts", "pickMessage", [message, hashes.0, record]) as? String == pickMessage(message, hash: hashes.0, record: record))
      }
    }
  }
}

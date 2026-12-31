import Foundation
import Testing
@testable import GitAtlasKit

private struct Case {
  var preview: MergePreview
  var json: [String: Any]

  init(supported: Bool = true, conflicts: [String] = [], error: String? = nil, incoming: Int = 0, files: Int = 0, fastForward: Bool = false,
       overlap: [String] = [], staged: [String] = [], uncommitted: Int = 0) {
    preview = MergePreview(supported: supported, base: "main", target: "feature/x", conflicts: conflicts, error: error, incoming: (0..<min(incoming, 3)).map { "abcdef\($0)" },
                           incomingCount: incoming, files: files, additions: 10, deletions: 2, fastForward: fastForward, overlap: overlap, staged: staged, uncommitted: uncommitted)
    json = [
      "supported": supported, "base": "main", "target": "feature/x", "conflicts": conflicts, "error": error as Any? ?? NSNull(), "incoming": (0..<min(incoming, 3)).map { "abcdef\($0)" },
      "incomingCount": incoming, "files": files, "additions": 10, "deletions": 2, "fastForward": fastForward, "overlap": overlap, "staged": staged, "uncommitted": uncommitted,
    ]
  }
}

private func call(_ function: String, _ args: [Any]) throws -> Any? { try extensionCall("core/merge/text.ts", function, args) }

@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension next to this project"))
struct MergeDialogParityTests {
  private let cases = [
    Case(), Case(incoming: 1, files: 1, fastForward: true), Case(incoming: 4, files: 5), Case(conflicts: ["a.txt", "b.txt"], incoming: 2, files: 3),
    Case(conflicts: ["a.txt"], incoming: 1, files: 2), Case(incoming: 3, files: 1, overlap: ["a.txt"], staged: ["a.txt"], uncommitted: 3),
    Case(incoming: 3, files: 1, fastForward: true, staged: ["x", "y"], uncommitted: 1), Case(incoming: 2, files: 2, overlap: ["a", "b"], uncommitted: 5),
    Case(incoming: 2, files: 2, uncommitted: 1), Case(error: "refusing to merge unrelated histories", incoming: 2), Case(supported: false, incoming: 2),
  ]

  @Test func theMergeDialogsWordsMatchTheExtension() throws {
    for one in cases {
      let (preview, json) = (one.preview, one.json)
      #expect(try call("incomingSummary", [json]) as? String == incomingSummary(preview))
      #expect(try call("overlapText", [json]) as? String == overlapText(preview))
      #expect(try call("confirmLabel", [json]) as? String == mergeConfirmLabel(preview))
      #expect(try call("fastForwardHint", [json]) as? String == fastForwardHint(preview))
      for (word, mode) in [("ff", MergeMode.fastForward), ("no-ff", .noFastForward)] {
        #expect(try call("stagedBlock", [json, word]) as? String == stagedBlock(preview, mode: mode), "\(word)")
      }
    }
    #expect(try call("confirmLabel", [NSNull()]) as? String == mergeConfirmLabel(nil))
    #expect(try call("fastForwardHint", [NSNull()]) as? String == fastForwardHint(nil))
    for count in [1, 2, 7] { #expect(try call("conflictTitle", [count]) as? String == mergeConflictTitle(count)) }
  }
}

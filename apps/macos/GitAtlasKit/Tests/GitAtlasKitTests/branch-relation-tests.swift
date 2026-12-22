import Foundation
import Testing
@testable import GitAtlasKit

// What a branch dragged onto a commit would do equals what the extension says, for every pair of commits of a repository with a merge, and
// the hint says the extension's words.
@Suite(.enabled(if: ExtensionDump.available, "needs node and the extension in apps/vscode"))
struct BranchRelationTests {
  struct Theirs: Decodable {
    var kind: String
    var count: Int?
  }

  @Test func everyPairEqualsTheExtensions() async throws {
    let scene = try await MovePickScene.make()
    try await scene.repo.sh("merge", "--no-ff", "-q", "-m", "Merge side", "side")
    let graph = try await readGraph(scene.repo.git, filter: GraphFilter(), limit: 100)
    let hashes = graph.rows.map(\.hash) + ["0000000000000000000000000000000000000000"]
    let pairs = hashes.flatMap { tip in hashes.map { [tip, $0] } }
    let input: [String: Any] = ["rows": try JSONSerialization.jsonObject(with: JSONEncoder().encode(graph.rows)), "pairs": pairs]
    let text = String(decoding: try JSONSerialization.data(withJSONObject: input), as: UTF8.self)
    let (code, data) = try ExtensionDump.node([ExtensionDump.project.appendingPathComponent("tools/dump-relations.mts").path, text], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])
    #expect(code == 0)
    let theirs = try JSONDecoder().decode([Theirs?].self, from: data)
    #expect(theirs.count == pairs.count)
    var kinds = Set<String>()
    for (index, pair) in pairs.enumerated() {
      let ours = relate(graph.rows, tip: pair[0], target: pair[1])
      let expected: BranchRelation? = theirs[index].map { answer in
        switch answer.kind {
        case "same": .same
        case "forward": .forward(count: answer.count ?? -1)
        case "back": .back(count: answer.count ?? -1)
        default: .diverged
        }
      }
      #expect(ours == expected, "\(pair[0].prefix(7)) to \(pair[1].prefix(7))")
      kinds.insert(theirs[index]?.kind ?? "unknown")
    }
    // The scene has every kind, so the comparison above means something.
    #expect(kinds == ["same", "forward", "back", "diverged", "unknown"])
  }

  @Test func theHintSaysWhatTheExtensionSays() {
    #expect(dragHint(branch: "side", relation: .same) == nil)
    #expect(dragHint(branch: "side", relation: .forward(count: 1)) == DragHint(title: "Fast-forward", text: "adds 1 commit · drop to confirm"))
    #expect(dragHint(branch: "side", relation: .forward(count: 3))?.text == "adds 3 commits · drop to confirm")
    #expect(dragHint(branch: "side", relation: .back(count: 2)) == DragHint(title: "Moves the branch back", text: "2 commits leave side · drop to confirm"))
    #expect(dragHint(branch: "side", relation: .diverged) == DragHint(title: "Not a fast-forward", text: "drop to see what changes"))
    #expect(dragHint(branch: "side", relation: nil) == DragHint(title: "Move side here", text: "drop to see what changes"))
  }
}

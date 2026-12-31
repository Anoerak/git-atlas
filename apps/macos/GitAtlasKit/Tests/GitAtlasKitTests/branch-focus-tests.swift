import Foundation
import Testing
@testable import GitAtlasKit

// The commits that light up for a focused branch equal what the extension's own focus code lights up, on the rows of a real repository
// with a merge, a branch off an older commit and uncommitted changes.
@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension in apps/vscode"))
struct BranchFocusTests {
  struct Answer: Decodable {
    struct Base: Decodable { var name: String; var hash: String }
    struct Query: Decodable { var hashes: [String]; var keys: [String] }
    var base: Base?
    var queries: [Query]
  }

  private func scene() async throws -> (graph: GraphData, refs: RefsData, scene: MovePickScene) {
    let scene = try await MovePickScene.make()
    try await scene.repo.sh("merge", "--no-ff", "-q", "-m", "Merge side", "side")
    try scene.repo.write("scratch.txt", "x\n")
    let graph = try await readGraph(scene.repo.git, filter: GraphFilter(), limit: 100)
    return (graph, try await readRefs(scene.repo.git), scene)
  }

  private func theirs(_ graph: GraphData, _ refs: RefsData, _ queries: [(tip: String, current: Bool)]) throws -> Answer {
    let rows = try JSONSerialization.jsonObject(with: JSONEncoder().encode(graph.rows))
    let refsJSON = try JSONSerialization.jsonObject(with: JSONEncoder().encode(refs))
    let input: [String: Any] = ["rows": rows, "refs": refsJSON, "queries": queries.map { ["tip": $0.tip, "isCurrent": $0.current] }]
    let text = String(decoding: try JSONSerialization.data(withJSONObject: input), as: UTF8.self)
    let (code, data) = try ExtensionDump.node([ExtensionDump.project.appendingPathComponent("tools/dump-focus.mts").path, text], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])
    #expect(code == 0)
    return try JSONDecoder().decode(Answer.self, from: data)
  }

  @Test func theLitCommitsAndLanesEqualTheExtensions() async throws {
    let (graph, refs, scene) = try await scene()
    let main = try await scene.hash("main")
    let tips: [(String, String, Bool)] = [
      ("main", main, true), ("side", scene.s2, false), ("conf", scene.conf, false), ("dup", scene.dup, false),
      ("old", scene.c1, false), ("a commit in the middle of side", scene.s1, false),
    ]
    let answer = try theirs(graph, refs, tips.map { ($0.1, $0.2) })
    let base = baseTip(refs)
    #expect(base?.name == answer.base?.name && base?.hash == answer.base?.hash)
    for (index, (label, tip, current)) in tips.enumerated() {
      let set = focusSet(graph.rows, tip: tip, base: base?.hash, isCurrent: current)
      #expect(set.sorted() == answer.queries[index].hashes, "\(label): the commits")
      #expect(focusKeys(set).sorted() == answer.queries[index].keys, "\(label): the lanes")
    }
  }

  @Test func theWordsOfTheBarAndWhatBadgesCanBeFocused() async throws {
    let (graph, refs, scene) = try await scene()
    // side was merged into main, so it has nothing of its own left and only its tip lights up.
    let side = planFocus(rows: graph.rows, refs: refs, label: "side", kind: .local, tip: scene.s2)
    #expect(side?.lit == 1 && side?.hashes == [scene.s2])
    let conf = planFocus(rows: graph.rows, refs: refs, label: "conf", kind: .local, tip: scene.conf)
    #expect(conf?.lit == 1 && conf?.total == graph.rows.filter { $0.wip == nil }.count)
    #expect(conf?.text == "Focused on conf · 1 of \(conf?.total ?? 0) commits at full strength")
    let main = planFocus(rows: graph.rows, refs: refs, label: "main", kind: .head, tip: try await scene.hash("main"))
    #expect(main?.hashes.contains(wipHash) == true && main?.lit == (main?.hashes.count ?? 1) - 1)
    #expect(planFocus(rows: graph.rows, refs: refs, label: "v1", kind: .tag, tip: scene.c1) == nil)
    #expect(planFocus(rows: graph.rows, refs: refs, label: "stash@{0}", kind: .stash, tip: scene.c1) == nil)
    #expect(planFocus(rows: [], refs: refs, label: "side", kind: .local, tip: scene.s2) == nil)
  }
}

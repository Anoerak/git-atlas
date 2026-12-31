import Foundation
import Testing
@testable import GitAtlasKit

// The port's plans against the extension's own readers, field by field, on one repository with every case in it.
@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension next to this project"))
struct MovePickReadTests {
  @Test func theMovePlansEqualTheExtensions() async throws {
    let scene = try await MovePickScene.make()
    let main = try await scene.hash("main")
    let oldTip = try await scene.hash("old")
    let queries: [(String, String)] = [
      ("old", main), ("old", scene.c2), ("old", oldTip), ("main", scene.c1), ("main", main), ("side", main), ("side", scene.s1), ("conf", main),
    ]
    let theirs = try PlanDump.run(scene.repo, moves: queries, picks: []).moves
    for (index, query) in queries.enumerated() {
      let ours = try await readMovePlan(scene.repo.git, branch: query.0, to: query.1)
      #expect(ours == theirs[index], "move \(query.0) to \(shortHash(query.1)): \(ours.kind)")
    }
    let kinds = try await queries.asyncMap { try await readMovePlan(scene.repo.git, branch: $0.0, to: $0.1).kind }
    #expect(kinds == [.forward, .forward, .same, .back, .same, .diverged, .back, .diverged])
  }

  @Test func thePickPlansEqualTheExtensions() async throws {
    let scene = try await MovePickScene.make()
    let queries: [(String, String)] = [
      (scene.s1, "main"), (scene.s2, "main"), (scene.conf, "main"), (scene.c2, "old"), (scene.c2, "main"), (scene.dup, "main"),
      (scene.c3, "old"), (scene.s1, "side"), (scene.c3, "main"), (scene.s1, "conf"),
    ]
    let theirs = try PlanDump.run(scene.repo, moves: [], picks: queries).picks
    for (index, query) in queries.enumerated() {
      let ours = try await readPickPlan(scene.repo.git, hash: query.0, target: query.1)
      #expect(ours == theirs[index], "pick \(shortHash(query.0)) onto \(query.1)")
    }
    let plans = try await queries.asyncMap { try await readPickPlan(scene.repo.git, hash: $0.0, target: $0.1) }
    #expect(plans[0].current && plans[0].usable, "onto the checked-out branch")
    #expect(plans[1].current, "onto main")
    let onSide = try await readPickPlan(scene.repo.git, hash: scene.s2, target: "conf")
    #expect(onSide.conflicts == ["c.txt"] && onSide.files.first?.conflict == "edited here, missing on conf")
    #expect(onSide.note?.contains("which conf does not have either") == true)
    #expect(plans[3].usable && plans[3].conflicts.isEmpty)
    #expect(plans[4].alreadyHas && !plans[4].usable)
    #expect(plans[5].empty && plans[5].current && plans[5].usable, "the same change is there, but main is checked out, so git decides")
  }
}

extension Sequence {
  func asyncMap<T>(_ transform: (Element) async throws -> T) async rethrows -> [T] {
    var out: [T] = []
    for item in self { out.append(try await transform(item)) }
    return out
  }
}

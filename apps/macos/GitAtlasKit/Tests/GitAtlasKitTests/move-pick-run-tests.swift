import Foundation
import Testing
@testable import GitAtlasKit

struct MovePickRunTests {
  private func status(_ scene: MovePickScene) async throws -> String { try await scene.repo.sh("status", "--porcelain") }

  @Test func aBranchThatIsNotCheckedOutMovesForwardWithoutTouchingTheTree() async throws {
    let scene = try await MovePickScene.make()
    let before = try await scene.hash("HEAD")
    let message = try await moveBranch(scene.repo.git, branch: "old", hash: scene.c2)
    #expect(message == "Moved old to \(shortHash(scene.c2)).")
    #expect(try await scene.hash("old") == scene.c2)
    #expect(try await scene.hash("HEAD") == before)
    #expect(try await status(scene) == "")
    #expect(try await scene.repo.sh("reflog", "show", "-1", "old").contains("Git Atlas: move old to \(shortHash(scene.c2))"))
  }

  @Test func theCheckedOutBranchMovesForwardWithAMergeAndOnlyForward() async throws {
    let scene = try await MovePickScene.make()
    try await scene.repo.sh("switch", "-q", "old")
    try await moveBranch(scene.repo.git, branch: "old", hash: scene.c2)
    #expect(try await scene.hash("old") == scene.c2)
    #expect(FileManager.default.fileExists(atPath: scene.repo.path + "/b.txt"), "the files were updated")
    let refused = await refusal { try await moveBranch(scene.repo.git, branch: "old", hash: scene.c1) }
    #expect(refused == "old is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.")
    let same = await refusal { try await moveBranch(scene.repo.git, branch: "old", hash: scene.c2) }
    #expect(same == "old is already at \(shortHash(scene.c2)).")
  }

  @Test func aCherryPickOntoAnotherBranchBuildsACommitAndLeavesEverythingElseAlone() async throws {
    let scene = try await MovePickScene.make()
    let head = try await scene.hash("HEAD")
    let oldTip = try await scene.hash("old")
    let message = try await pickOnto(scene.repo.git, hash: scene.c2, target: "old", record: true, checkout: false)
    let created = try await scene.hash("old")
    #expect(message == "Put \(shortHash(scene.c2)) on old as \(shortHash(created)).")
    #expect(try await scene.hash("old~1") == oldTip)
    #expect(try await scene.hash("HEAD") == head)
    #expect(try await status(scene) == "")
    let body = try await scene.repo.sh("show", "-s", "--format=%B", created)
    #expect(body.hasPrefix("c2\n\n(cherry picked from commit \(scene.c2))"))
    let author = { (rev: String) in try await scene.repo.sh("show", "-s", "--format=%an|%ae|%aI", rev) }
    #expect(try await author(created) == author(scene.c2))
    #expect(try await scene.repo.sh("show", "\(created):b.txt") == "b\n")
  }

  @Test func theRecordLineCanBeLeftOutAndTheBranchCheckedOutAfterwards() async throws {
    let scene = try await MovePickScene.make()
    try await pickOnto(scene.repo.git, hash: scene.c2, target: "old", record: false, checkout: true)
    #expect(try await currentBranch(scene.repo.git) == "old")
    #expect(try await scene.repo.sh("show", "-s", "--format=%B", "old").contains("cherry picked") == false)
    #expect(FileManager.default.fileExists(atPath: scene.repo.path + "/b.txt"))
  }

  @Test func theCheckedOutBranchUsesAnOrdinaryCherryPick() async throws {
    let scene = try await MovePickScene.make()
    try await pickOnto(scene.repo.git, hash: scene.s1, target: "main", record: true, checkout: false)
    #expect(try await scene.repo.sh("show", "-s", "--format=%B", "HEAD").contains("(cherry picked from commit \(scene.s1))"))
    #expect(FileManager.default.fileExists(atPath: scene.repo.path + "/c.txt"))
  }

  @Test func whatCannotBeDoneIsRefusedInWords() async throws {
    let scene = try await MovePickScene.make()
    let git = scene.repo.git
    #expect(await refusal { try await pickOnto(git, hash: scene.s2, target: "conf", record: true, checkout: false) } == "1 file would conflict. Check out conf and cherry-pick there.")
    #expect(await refusal { try await pickOnto(git, hash: scene.c2, target: "main", record: true, checkout: false) } == "main already has \(shortHash(scene.c2)).")
    let dup = await refusal { try await pickOnto(git, hash: scene.dup, target: "old", record: true, checkout: false) }
    #expect(dup == nil, "dup adds b.txt, which old does not have")
    let again = await refusal { try await pickOnto(git, hash: scene.dup, target: "old", record: true, checkout: false) }
    #expect(again == "old already has this change, so there is nothing to add.")
  }
}

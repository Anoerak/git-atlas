import Foundation
@testable import GitAtlasKit

// main: c1 -> c2 (b.txt) -> c3 (a.txt changed). `old` stays at c1 and tracks main. `side` has s1 (creates c.txt) and s2 (edits it) from c1.
// `conf` changes a.txt differently from c3. `dup` adds the same b.txt as c2. HEAD is on main.
struct MovePickScene {
  let repo: FixtureRepo
  let c1, c2, c3, s1, s2, conf, dup: String

  static func make() async throws -> MovePickScene {
    let repo = try await FixtureRepo()
    func hash(_ rev: String) async throws -> String { try await repo.sh("rev-parse", rev).trimmingCharacters(in: .whitespacesAndNewlines) }
    try await repo.commit("c1", file: "a.txt", text: "a\n")
    let c1 = try await hash("HEAD")
    for branch in ["old", "side", "conf", "dup"] { try await repo.sh("branch", branch) }
    try await repo.commit("c2", file: "b.txt", text: "b\n")
    let c2 = try await hash("HEAD")
    try await repo.commit("c3", file: "a.txt", text: "a-main\n")
    let c3 = try await hash("HEAD")
    try await repo.sh("switch", "-q", "side")
    try await repo.commit("s1", file: "c.txt", text: "c\n")
    let s1 = try await hash("HEAD")
    try await repo.commit("s2", file: "c.txt", text: "c2\n")
    let s2 = try await hash("HEAD")
    try await repo.sh("switch", "-q", "conf")
    try await repo.commit("conf", file: "a.txt", text: "a-conf\n")
    let conf = try await hash("HEAD")
    try await repo.sh("switch", "-q", "dup")
    try await repo.commit("dup", file: "b.txt", text: "b\n")
    let dup = try await hash("HEAD")
    try await repo.sh("switch", "-q", "main")
    try await repo.sh("branch", "--set-upstream-to=main", "old")
    return MovePickScene(repo: repo, c1: c1, c2: c2, c3: c3, s1: s1, s2: s2, conf: conf, dup: dup)
  }

  func hash(_ rev: String) async throws -> String { try await repo.sh("rev-parse", rev).trimmingCharacters(in: .whitespacesAndNewlines) }
}

// The message of an ActionRefused, or nil when the step went through.
func refusal(_ step: () async throws -> Void) async -> String? {
  do {
    try await step()
    return nil
  } catch let error as ActionRefused {
    return error.message
  } catch {
    return "other error: \(error)"
  }
}

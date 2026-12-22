import Foundation
@testable import GitAtlasKit

extension FixtureRepo {
  func head() async throws -> String { try await git.run(["rev-parse", "HEAD"]).trimmingCharacters(in: .whitespacesAndNewlines) }
  func rev(_ ref: String) async throws -> String { try await git.run(["rev-parse", ref]).trimmingCharacters(in: .whitespacesAndNewlines) }
  func lines(_ args: String...) async throws -> [String] { try await git.run(args).components(separatedBy: "\n").filter { !$0.isEmpty } }

  // A bare repository next to this one, added as the remote "origin" with everything pushed.
  func addOrigin(_ name: String = "origin") async throws -> String {
    let bare = (root as NSString).appendingPathComponent("\(name).git")
    try await sh("init", "-q", "--bare", "-b", "main", bare)
    try await sh("remote", "add", name, bare)
    try await sh("push", "-q", name, "--all")
    return bare
  }

  // main and a branch that both change a.txt from the same start, so merging or rebasing one onto the other stops on a conflict.
  static func conflicting() async throws -> FixtureRepo {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "base\n")
    try await repo.sh("checkout", "-q", "-b", "other")
    try await repo.commit("other change", file: "a.txt", text: "other\n")
    try await repo.sh("checkout", "-q", "main")
    try await repo.commit("main change", file: "a.txt", text: "main\n")
    return repo
  }
}

func refused(_ work: () async throws -> Void) async -> String? {
  do { try await work(); return nil } catch let error as ActionRefused { return error.message } catch { return "other error: \(error)" }
}

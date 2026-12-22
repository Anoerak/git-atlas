import Foundation
@testable import GitAtlasKit

// Repositories with a known shape: branches, a merge, tags, a remote that is ahead and behind, a stash and a dirty tree.
enum Scenario {
  static func busy() async throws -> FixtureRepo {
    let r = try await FixtureRepo()
    try await r.commit("root", file: "a.txt", text: "one\n")
    try await r.sh("tag", "v1")
    try await r.sh("checkout", "-q", "-b", "feature")
    try await r.commit("feature one")
    try await r.commit("feature two")
    try await r.sh("checkout", "-q", "main")
    try await r.commit("main one")
    try await r.sh("merge", "-q", "--no-ff", "-m", "Merge feature", "feature")
    try await r.sh("branch", "topic", "HEAD~1")
    try await r.sh("branch", "old", "v1")
    try await r.sh("tag", "-a", "v2", "-m", "release 2")

    let origin = (r.root as NSString).appendingPathComponent("origin.git")
    try await r.sh("clone", "-q", "--bare", r.path, origin)
    try await r.sh("remote", "add", "origin", origin)
    try await r.sh("fetch", "-q", "origin")
    try await r.sh("branch", "-q", "-u", "origin/main", "main")
    let other = (r.root as NSString).appendingPathComponent("other")
    try await r.sh("clone", "-q", origin, other)
    try await r.commit("pushed by someone else", in: other)
    try await r.sh("push", "-q", "origin", "main", in: other)
    try await r.sh("fetch", "-q", "origin")
    try await r.commit("local only")

    try r.write("a.txt", "parked\n")
    try await r.sh("stash", "push", "-q", "-m", "parked")
    try await r.commit("after the stash")

    try r.write("a.txt", "modified\nline\n")
    try r.write("new.txt", "staged\n")
    try await r.sh("add", "new.txt")
    try await r.sh("mv", "feature-one.txt", "renamed.txt")
    try r.write("loose file.txt", "untracked\n")
    return r
  }

  // The repository stops in `kind` with c.txt in conflict.
  static func conflict(_ kind: OperationKind) async throws -> FixtureRepo {
    let r = try await FixtureRepo()
    try await r.commit("base", file: "c.txt", text: "base\n")
    try await r.sh("checkout", "-q", "-b", "other")
    try await r.commit("other change", file: "c.txt", text: "other\n")
    try await r.commit("other two", file: "d.txt", text: "d\n")
    try await r.sh("checkout", "-q", "main")
    try await r.commit("main change", file: "c.txt", text: "main\n")
    switch kind {
    case .merge: await r.attempt("merge", "other")
    case .rebase:
      try await r.sh("checkout", "-q", "other")
      await r.attempt("rebase", "main")
    case .cherryPick: await r.attempt("cherry-pick", "other~1")
    case .revert:
      try await r.commit("main later", file: "c.txt", text: "later\n")
      await r.attempt("revert", "--no-edit", "HEAD~1")
    }
    return r
  }
}

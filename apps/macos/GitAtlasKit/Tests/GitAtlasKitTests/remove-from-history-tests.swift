import Foundation
import Testing
@testable import GitAtlasKit

private let secret = "TOKEN=not-a-real-one\n"

extension FixtureRepo {
  fileprivate var bare: String { (root as NSString).appendingPathComponent("remote.git") }

  fileprivate func out(_ args: [String], in dir: String? = nil) async throws -> [String] {
    let runner = dir.map { GitRunner(cwd: $0, extraEnv: FixtureRepo.env) } ?? git
    return try await runner.run(args).split(separator: "\n").map(String.init)
  }

  fileprivate func addRemote() async throws {
    try await sh("init", "-q", "--bare", "-b", "main", bare)
    try await sh("remote", "add", "origin", bare)
  }

  // What each commit of a branch or tag says about itself, and the files it has, oldest first.
  fileprivate func story(of ref: String, without: Set<String> = [], in dir: String? = nil) async throws -> [String] {
    var story: [String] = []
    for id in try await out(["rev-list", "--topo-order", "--reverse", ref, "--"], in: dir) {
      let who = try await out(["log", "-1", "--format=%an <%ae> %ad|%cn <%ce> %cd|%B", "--date=raw", id, "--"], in: dir)
      let files = try await out(["-c", "core.quotepath=false", "ls-tree", "-r", id], in: dir).filter { line in
        !without.contains(String(line.split(separator: "\t", maxSplits: 1).last ?? ""))
      }
      story.append((who + files).joined(separator: "\n"))
    }
    return story
  }

  fileprivate func holds(_ path: String, in dir: String? = nil) async throws -> Bool {
    try await !out(["log", "--all", "--full-history", "--format=%h", "--", path], in: dir).isEmpty
  }

  fileprivate func has(_ object: String, in dir: String? = nil) async -> Bool {
    let runner = dir.map { GitRunner(cwd: $0, extraEnv: FixtureRepo.env) } ?? git
    return await runner.probe(["cat-file", "-e", object]) != nil
  }

  fileprivate func id(_ name: String, in dir: String? = nil) async throws -> String {
    try await out(["rev-parse", name], in: dir)[0]
  }
}

// main and feature, tags of both kinds, a remote with a branch that is not checked out here, and a commit not pushed yet.
private func sharedHistory() async throws -> FixtureRepo {
  let repo = try await FixtureRepo()
  try await repo.addRemote()
  try await repo.commit("start", file: "a.txt")
  try await repo.write("config/.env", secret)
  try await repo.write("sp ace.txt", "spaced\n")
  try await repo.write("café \"quoted\".txt", "odd\n")
  try await repo.commit("add settings", file: "b.txt")
  try await repo.sh("tag", "light")
  try await repo.sh("tag", "-a", "v1", "-m", "release one")
  try await repo.sh("switch", "-q", "-c", "feature")
  try await repo.commit("feature work")
  try await repo.sh("switch", "-q", "-c", "theirs", "main")
  try await repo.commit("their work")
  try await repo.sh("switch", "-q", "main")
  try await repo.sh("merge", "-q", "--no-ff", "feature", "-m", "merge feature")
  try FileManager.default.removeItem(atPath: repo.path + "/a.txt")
  try await repo.commit("a file becomes a folder", file: "a.txt/inner")
  try await repo.sh("push", "-q", "origin", "main", "feature", "theirs", "light", "v1")
  try await repo.sh("branch", "-q", "-D", "theirs")
  try await repo.commit("not pushed yet")
  return repo
}

@Suite struct RemoveFromHistoryTests {
  @Test func planningWritesNothing() async throws {
    let repo = try await sharedHistory()
    let before = try await repo.out(["count-objects", "-v"]) + repo.out(["for-each-ref"])
    let plan = try await planRemoval(repo.git, paths: ["config/.env"])
    #expect(try await repo.out(["count-objects", "-v"]) + repo.out(["for-each-ref"]) == before)
    #expect(plan.branches == ["feature", "main"])
    #expect(plan.tags == ["light", "v1"])
    #expect(plan.remoteBranches == ["origin/feature", "origin/main", "origin/theirs"])
    // Every commit after the first has the file.
    #expect(plan.holding == 6 && plan.rewritten == 6)
    #expect(plan.others.isEmpty && plan.twins.isEmpty && plan.unsigned == 0)
  }

  @Test func theFileLeavesEveryBranchAndTagAndNothingElseChanges() async throws {
    let repo = try await sharedHistory()
    let refs = ["refs/heads/main", "refs/heads/feature", "refs/tags/light", "refs/tags/v1"]
    var stories: [String: [String]] = [:]
    for ref in refs { stories[ref] = try await repo.story(of: ref, without: ["config/.env"]) }
    let first = try await repo.out(["rev-list", "--max-parents=0", "main"])
    let remote = try await repo.out(["for-each-ref"], in: repo.bare)

    try await applyRemoval(repo.git, planRemoval(repo.git, paths: ["config/.env"]))

    for ref in refs { #expect(try await repo.story(of: ref) == stories[ref], "\(ref)") }
    #expect(try await repo.out(["log", "--branches", "--tags", "--full-history", "--format=%h", "--", "config/.env"]).isEmpty)
    #expect(try await repo.out(["rev-list", "--max-parents=0", "main"]) == first)
    _ = try await repo.sh("fsck", "--full", "--strict")
    #expect(try await repo.out(["cat-file", "tag", "v1"]).contains("tag v1"))
    // The file stays in the folder, and nothing was sent.
    #expect(FileManager.default.fileExists(atPath: repo.path + "/config/.env"))
    #expect(try await repo.out(["status", "--porcelain"]) == ["?? config/"])
    #expect(try await repo.out(["for-each-ref"], in: repo.bare) == remote)
    #expect(try await pendingRemoval(repo.git) == PendingRemoval(remoteBranches: ["origin/feature", "origin/main", "origin/theirs"], tags: ["light", "v1"]))
    #expect(try await removalBlocker(repo.git) != nil)
  }

  @Test func pushingReplacesWhatTheRemoteHadAndNoMore() async throws {
    let repo = try await sharedHistory()
    let blob = try await repo.id("main:config/.env")
    var stories: [String: [String]] = [:]
    for ref in ["main", "feature", "theirs", "light", "v1"] {
      stories[ref] = try await repo.story(of: "refs/\(["light", "v1"].contains(ref) ? "tags" : "heads")/\(ref)", without: ["config/.env"], in: repo.bare)
    }
    let plan = try await planRemoval(repo.git, paths: ["config/.env"])
    try await applyRemoval(repo.git, plan)
    #expect(try await pushRemoval(repo.git).isEmpty)

    #expect(try await !repo.holds("config/.env", in: repo.bare))
    // The same history without the file, so the commit that was never pushed is still only here.
    for ref in ["main", "feature", "theirs", "light", "v1"] {
      let full = "refs/\(["light", "v1"].contains(ref) ? "tags" : "heads")/\(ref)"
      #expect(try await repo.story(of: full, in: repo.bare) == stories[ref], "\(ref)")
    }
    #expect(try await repo.out(["rev-list", "--count", "origin/main..main"]) == ["1"])
    #expect(try await pendingRemoval(repo.git).isEmpty)

    #expect(try await purgeRemoved(repo.git, plan).isEmpty)
    #expect(await !repo.has(blob))
  }

  // A clone has the file in the pack it was downloaded in, and names it in FETCH_HEAD.
  @Test func aCloneForgetsTheContentAfterThePush() async throws {
    let source = try await sharedHistory()
    let clone = (source.root as NSString).appendingPathComponent("clone")
    try await source.sh("clone", "-q", "--no-local", source.bare, clone)
    let git = GitRunner(cwd: clone, extraEnv: FixtureRepo.env)
    _ = try await git.run(["fetch", "-q", "origin"])
    let blob = try await source.id("origin/main:config/.env", in: clone)
    let plan = try await planRemoval(git, paths: ["config/.env"])
    // The other branches are only the remote's here.
    #expect(plan.branches == ["main"])
    #expect(plan.remoteBranches == ["origin/feature", "origin/main", "origin/theirs"])
    try await applyRemoval(git, plan)
    #expect(try await pushRemoval(git).isEmpty)
    #expect(try await purgeRemoved(git, plan).isEmpty)
    #expect(await !source.has(blob, in: clone))
    #expect(try await !source.holds("config/.env", in: source.bare))
  }

  @Test func aRemoteSomeoneElsePushedToSinceIsLeftAsItIs() async throws {
    let repo = try await sharedHistory()
    let other = (repo.root as NSString).appendingPathComponent("other")
    try await repo.sh("clone", "-q", repo.bare, other)
    try await applyRemoval(repo.git, planRemoval(repo.git, paths: ["config/.env"]))
    try await repo.commit("pushed meanwhile", in: other)
    try await repo.sh("push", "-q", "origin", "main", in: other)
    let remote = try await repo.out(["for-each-ref"], in: repo.bare)
    // Fetching must not turn their commit into something that may be overwritten.
    try await repo.sh("fetch", "-q", "origin")
    await #expect(throws: GitError.self) { _ = try await pushRemoval(repo.git) }
    #expect(try await repo.out(["for-each-ref"], in: repo.bare) == remote)
    #expect(try await !pendingRemoval(repo.git).isEmpty)
    try await discardPendingRemoval(repo.git)
    #expect(try await pendingRemoval(repo.git).isEmpty)
  }

  @Test func aTagTheRemoteHasElsewhereIsLeftAndNamed() async throws {
    let repo = try await sharedHistory()
    try await repo.sh("tag", "-f", "light", "main")
    try await applyRemoval(repo.git, planRemoval(repo.git, paths: ["config/.env"]))
    let theirs = try await repo.id("refs/tags/light", in: repo.bare)
    #expect(try await pushRemoval(repo.git) == ["origin/light"])
    #expect(try await repo.id("refs/tags/light", in: repo.bare) == theirs)
    #expect(try await pendingRemoval(repo.git).isEmpty)
  }

  @Test func thingsThatWouldKeepTheOldCommitsStopIt() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "key.txt")
    try await repo.commit("two", file: "b.txt")
    #expect(try await removalBlocker(repo.git) == nil)

    try repo.write("b.txt", "changed\n")
    #expect(try await removalBlocker(repo.git) != nil)
    try await repo.sh("stash")
    #expect(try await removalBlocker(repo.git)?.contains("stash") == true)
    try await repo.sh("stash", "drop", "-q")

    try await repo.sh("worktree", "add", "-q", "../tree")
    #expect(try await removalBlocker(repo.git)?.contains("worktree") == true)
    try await repo.sh("worktree", "remove", "../tree")

    try await repo.sh("checkout", "-q", "--detach")
    #expect(try await removalBlocker(repo.git) != nil)
    try await repo.sh("checkout", "-q", "main")

    let shallow = (repo.root as NSString).appendingPathComponent("shallow")
    try await repo.sh("clone", "-q", "--depth", "1", "file://" + repo.path, shallow)
    #expect(try await removalBlocker(GitRunner(cwd: shallow, extraEnv: FixtureRepo.env))?.contains("shallow") == true)
  }

  @Test func aBranchThatMovedSinceThePlanStopsAllOfIt() async throws {
    let repo = try await sharedHistory()
    let plan = try await planRemoval(repo.git, paths: ["config/.env"])
    try await repo.sh("switch", "-q", "feature")
    try await repo.commit("after the plan")
    try await repo.sh("switch", "-q", "main")
    let before = try await repo.out(["for-each-ref"])
    await #expect(throws: GitError.self) { try await applyRemoval(repo.git, plan) }
    #expect(try await repo.out(["for-each-ref"]) == before)
  }

  @Test func aPathNoCommitHasIsRefused() async throws {
    let repo = try await sharedHistory()
    await #expect(throws: ActionRefused.self) { _ = try await planRemoval(repo.git, paths: ["config"]) }
    await #expect(throws: ActionRefused.self) { _ = try await planRemoval(repo.git, paths: ["nothing.txt"]) }
  }

  @Test func pathsAreListedOnceAndAsTheyAre() async throws {
    let repo = try await sharedHistory()
    let paths = try await historyPaths(repo.git)
    #expect(paths.contains("café \"quoted\".txt") && paths.contains("sp ace.txt") && paths.contains("a.txt/inner") && paths.contains("a.txt"))
    #expect(Set(paths).count == paths.count)
    try await applyRemoval(repo.git, planRemoval(repo.git, paths: ["café \"quoted\".txt", "a.txt"]))
    try await discardPendingRemoval(repo.git)
    // The folder that took the file's name stays.
    #expect(try await repo.out(["ls-tree", "-r", "--name-only", "main", "--", "a.txt"]) == ["a.txt/inner"])
    #expect(try await !repo.out(["-c", "core.quotepath=false", "ls-tree", "-r", "--name-only", "main"]).contains { $0.contains("quoted") })
  }

  @Test func theSameContentElsewhereIsPointedOutAndReportedAsStillThere() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "old/key.txt", text: secret)
    try await repo.sh("mv", "old/key.txt", "key.txt")
    try await repo.commit("moved", file: "b.txt")
    let plan = try await planRemoval(repo.git, paths: ["key.txt"])
    #expect(plan.twins == ["old/key.txt"])
    try await applyRemoval(repo.git, plan)
    #expect(try await purgeRemoved(repo.git, plan) == ["old/key.txt"])

    let both = try await planRemoval(repo.git, paths: ["old/key.txt"])
    try await applyRemoval(repo.git, both)
    #expect(try await purgeRemoved(repo.git, both).isEmpty)
    // A folder left empty goes with its file.
    #expect(try await repo.out(["ls-tree", "-r", "--name-only", "main"]) == ["b.txt"])
  }

  // No key is needed to see what happens to a signature: a header and a block in the message are enough.
  @Test func signaturesGoOnlyWhereTheCommitChanged() async throws {
    let repo = try await FixtureRepo()
    let block = "-----BEGIN PGP SIGNATURE-----\n \n made up\n -----END PGP SIGNATURE-----"
    func sign(_ name: String) async throws {
      var content = try await repo.git.run(["cat-file", "commit", name])
      content = content.replacingOccurrences(of: "\n\n", with: "\ngpgsig \(block)\n\n", options: [], range: content.range(of: "\n\n"))
      let id = try await repo.git.run(["hash-object", "-t", "commit", "-w", "--stdin"], stdin: content).trimmingCharacters(in: .whitespacesAndNewlines)
      try await repo.sh("update-ref", "refs/heads/main", id)
    }
    try await repo.commit("before", file: "a.txt")
    try await sign("main")
    let untouched = try await repo.id("main")
    try await repo.commit("the key", file: "key.txt")
    try await sign("main")
    let tag = "object \(try await repo.id("main"))\ntype commit\ntag signed\ntagger A <a@example.com> 1700000000 +0000\n\nrelease\n-----BEGIN PGP SIGNATURE-----\n\nmade up\n-----END PGP SIGNATURE-----\n"
    let tagID = try await repo.git.run(["hash-object", "-t", "tag", "-w", "--stdin"], stdin: tag).trimmingCharacters(in: .whitespacesAndNewlines)
    try await repo.sh("update-ref", "refs/tags/signed", tagID)
    try await repo.sh("tag", "-a", "of-a-tag", "signed", "-m", "a tag of a tag")

    let plan = try await planRemoval(repo.git, paths: ["key.txt"])
    #expect(plan.unsigned == 1 && plan.rewritten == 1)
    #expect(plan.tags == ["of-a-tag", "signed"])
    try await applyRemoval(repo.git, plan)
    #expect(try await repo.id("main~1") == untouched)
    #expect(try await !repo.git.run(["cat-file", "commit", "main"]).contains("gpgsig"))
    #expect(try await repo.git.run(["cat-file", "tag", "signed"]).hasSuffix("\n\nrelease\n"))
    #expect(try await repo.out(["cat-file", "tag", "of-a-tag"]).contains("tag of-a-tag"))
    #expect(try await repo.id("of-a-tag^{commit}") == repo.id("main"))
  }

  @Test func theBackupHoldsWhatWasThereAndStaysOutsideTheRepository() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "key.txt", text: secret)
    try await repo.commit("two", file: "b.txt")
    let plan = try await planRemoval(repo.git, paths: ["key.txt"])
    await #expect(throws: ActionRefused.self) { try await applyRemoval(repo.git, plan, backup: repo.path + "/backup.bundle") }
    let backup = (repo.root as NSString).appendingPathComponent("backup.bundle")
    try await applyRemoval(repo.git, plan, backup: backup)
    let restored = (repo.root as NSString).appendingPathComponent("restored")
    try await repo.sh("clone", "-q", backup, restored)
    #expect(try await repo.holds("key.txt", in: restored))
  }

  @Test func aRepositoryWithLongerHashesWorksToo() async throws {
    let repo = try await FixtureRepo(initialise: false)
    try await repo.sh("init", "-q", "-b", "main", "--object-format=sha256")
    try await repo.commit("one", file: "key.txt", text: secret)
    try await repo.commit("two", file: "b.txt")
    try await applyRemoval(repo.git, planRemoval(repo.git, paths: ["key.txt"]))
    #expect(try await !repo.out(["log", "--branches", "--format=%H", "--", "key.txt"]).contains { !$0.isEmpty })
    _ = try await repo.sh("fsck", "--full", "--strict")
  }
}

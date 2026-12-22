import Foundation
import Testing
@testable import GitAtlasKit

// main has moved on after `feat` branched off it, and `feat` holds three commits (two of them touch the same file).
private func branchedRepo() async throws -> FixtureRepo {
  let repo = try await FixtureRepo()
  try await repo.commit("base", file: "base.txt", text: "base\n")
  try await repo.sh("checkout", "-q", "-b", "feat")
  try await repo.commit("add limiter", file: "limiter.txt", text: "limiter\n")
  try await repo.commit("add table", file: "table.txt", text: "table\n")
  try await repo.commit("fix limiter", file: "limiter.txt", text: "limiter fixed\n")
  try await repo.sh("checkout", "-q", "main")
  try await repo.commit("main moves", file: "main.txt", text: "main\n")
  try await repo.sh("checkout", "-q", "feat")
  return repo
}

private func subjects(_ repo: FixtureRepo, _ range: String = "main..HEAD") async throws -> [String] {
  try await repo.git.run(["log", "--format=%s", range]).components(separatedBy: "\n").filter { !$0.isEmpty }
}

private func start(_ repo: FixtureRepo, edit: (inout RebasePlan) -> Void = { _ in }) async throws -> (RebaseSource, RebasePlan, CommitIndex, RebaseRun) {
  let source = try await readRebaseSource(repo.git, onto: "main", defaults: RebaseDefaults(autostash: false, backup: true, forcePushAllowed: true))
  #expect(source.error == nil)
  var plan = RebasePlan(commits: source.commits, autoSquash: false)
  edit(&plan)
  let index = indexCommits(source.commits)
  let onto = try await repo.git.run(["rev-parse", "main"]).trimmingCharacters(in: .whitespacesAndNewlines)
  let run = RebaseRun(onto: onto, label: "main", head: source.headHash, steps: plan.steps(index), options: RebaseOptions(autostash: false, backup: true))
  return (source, plan, index, run)
}

struct RebaseRunTests {
  @Test func theSourceListsTheBranchCommitsNewestFirstWithTheirCounts() async throws {
    let repo = try await branchedRepo()
    let source = try await readRebaseSource(repo.git, onto: "main")
    #expect(source.error == nil)
    #expect(source.branch == "feat")
    #expect(source.commits.map(\.subject) == ["fix limiter", "add table", "add limiter"])
    #expect(source.commits.allSatisfy { $0.kind == .pick && !$0.pushed })
    #expect(source.base.subject == "main moves")
    #expect(source.commits[0].files == 1 && source.commits[0].additions == 1 && source.commits[0].deletions == 1)
    #expect(source.commits[0].badges.contains { $0.label == "feat" })
    #expect(source.backupName == "feat-before-rebase")
  }

  @Test func aBaseThatCannotBeRebasedOntoSaysWhy() async throws {
    let repo = try await branchedRepo()
    #expect(try await readRebaseSource(repo.git, onto: "nowhere").error == "nowhere is not a commit of this repository.")
    #expect(try await readRebaseSource(repo.git, onto: "feat").error == "feat is already at feat, so there is nothing to rebase.")
    try await repo.sh("checkout", "-q", "--detach")
    #expect(try await readRebaseSource(repo.git, onto: "main").error == "Check out a branch before rebasing it.")
  }

  @Test func theCheckPassesACleanPlanAndNamesTheFileThatWouldClash() async throws {
    let repo = try await branchedRepo()
    let (_, _, _, clean) = try await start(repo)
    let ok = try await checkRebase(repo.git, onto: clean.onto, steps: clean.steps)
    #expect(ok.supported && ok.error == nil)
    #expect(ok.steps.map(\.state) == [.ok, .ok, .ok])

    // Dropping the first commit leaves "fix limiter" editing a file that no longer exists.
    let (_, _, _, dropped) = try await start(repo) { plan in
      let first = plan.replayOrder[0]
      plan = plan.setting(.drop, for: first)
    }
    let bad = try await checkRebase(repo.git, onto: dropped.onto, steps: dropped.steps)
    #expect(bad.steps.map(\.state) == [.skipped, .ok, .conflict])
    #expect(bad.steps[2].files == ["limiter.txt"])
  }

  @Test func theCheckTouchesNothing() async throws {
    let repo = try await branchedRepo()
    let before = try await repo.git.run(["for-each-ref", "--format=%(refname) %(objectname)"])
    let (_, _, _, run) = try await start(repo)
    _ = try await checkRebase(repo.git, onto: run.onto, steps: run.steps)
    #expect(try await repo.git.run(["for-each-ref", "--format=%(refname) %(objectname)"]) == before)
    #expect(try await repo.git.run(["status", "--porcelain"]).isEmpty)
  }

  @Test func squashRewordAndDropRewriteTheBranchAndKeepABackup() async throws {
    let repo = try await branchedRepo()
    let (_, _, _, run) = try await start(repo) { plan in
      let order = plan.replayOrder
      plan = plan.setting(.squash, for: order[1])
      plan = plan.setting(message: "Limiter and table\n\nOne commit", for: order[0])
      plan = plan.setting(.drop, for: order[2])
    }
    let outcome = try await runRebase(repo.git, run)
    #expect(!outcome.stopped)
    #expect(outcome.message.contains("onto main") && outcome.message.contains("feat-before-rebase"))
    #expect(try await subjects(repo) == ["Limiter and table"])
    #expect(try await repo.git.run(["log", "-1", "--format=%b"]).trimmingCharacters(in: .whitespacesAndNewlines) == "One commit")
    #expect(try await subjects(repo, "main..feat-before-rebase").count == 3)
    #expect(try await repo.git.run(["status", "--porcelain"]).isEmpty)
    #expect(!FileManager.default.fileExists(atPath: "\(repo.path)/.git/git-atlas-rebase"))
  }

  @Test func anEditStopStaysOpenUntilItIsContinued() async throws {
    let repo = try await branchedRepo()
    let (_, _, _, run) = try await start(repo) { plan in plan = plan.setting(.edit, for: plan.replayOrder[1]) }
    let outcome = try await runRebase(repo.git, run)
    #expect(outcome.stopped)
    #expect(await readOperation(repo.git) == .rebase)
    #expect(FileManager.default.fileExists(atPath: "\(repo.path)/.git/git-atlas-rebase/todo"))
    try await continueOperation(repo.git, kind: .rebase)
    #expect(await readOperation(repo.git) == nil)
    #expect(try await subjects(repo) == ["fix limiter", "add table", "add limiter"])
  }

  @Test func aPlanThatClashesStopsOnConflictsAndCanBeAborted() async throws {
    let repo = try await branchedRepo()
    let before = try await repo.git.run(["rev-parse", "HEAD"])
    let (_, _, _, run) = try await start(repo) { plan in plan = plan.setting(.drop, for: plan.replayOrder[0]) }
    let outcome = try await runRebase(repo.git, run)
    #expect(outcome.stopped)
    #expect(outcome.message.contains("conflicts"))
    try await abortOperation(repo.git, kind: .rebase)
    #expect(try await repo.git.run(["rev-parse", "HEAD"]) == before)
  }

  @Test func theRunRefusesWhatCouldNotBeRight() async throws {
    let repo = try await branchedRepo()
    let (_, _, _, run) = try await start(repo)
    var stale = run
    stale.head = String(repeating: "a", count: 40)
    await #expect(throws: ActionRefused.self) { _ = try await runRebase(repo.git, stale) }
    var empty = run
    empty.steps = []
    await #expect(throws: ActionRefused.self) { _ = try await runRebase(repo.git, empty) }
    var odd = run
    odd.steps[0].hash = "not a hash; rm -rf"
    await #expect(throws: ActionRefused.self) { _ = try await runRebase(repo.git, odd) }
  }
}

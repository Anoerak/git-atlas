import Foundation
import Testing
@testable import GitAtlasKit

private final class Counter: @unchecked Sendable {
  private let lock = NSLock()
  private var n = 0
  var value: Int { lock.withLock { n } }
  func tick() { lock.withLock { n += 1 } }
}

private func started(_ repo: FixtureRepo, debounce: TimeInterval = 0.2) async throws -> (RepoWatcher, Counter) {
  let counter = Counter()
  let watcher = try #require(await RepoWatcher.watch(repo.git, debounce: debounce) { counter.tick() })
  try await Task.sleep(for: .milliseconds(400))
  return (watcher, counter)
}

// A busy machine delivers file events late, so a test waits for the call it expects and not for a set time.
private func waitForCalls(_ counter: Counter, above previous: Int) async throws {
  for _ in 0..<200 where counter.value <= previous { try await Task.sleep(for: .milliseconds(50)) }
}

struct WatcherTests {
  @Test func theFilterKeepsStateAndWorkTreeFilesAndDropsObjectsLocksAndLogs() {
    let git = "/r/.git"
    for path in ["/r/src/a.ts", "/r/.git/HEAD", "/r/.git/index", "/r/.git/refs/heads/main", "/r/.git/rebase-merge/done", "/r/.git/MERGE_HEAD", "/r/.git/packed-refs"] {
      #expect(isRelevantChange(path, gitDir: git), "\(path)")
    }
    for path in ["/r/.git/objects/ab/cdef", "/r/.git/index.lock", "/r/.git/refs/heads/main.lock", "/r/.git/logs/HEAD", "/r/.git/COMMIT_EDITMSG", "/r/.git/hooks/pre-commit", "/r/.git", "/r/vendor/lib/.git/HEAD"] {
      #expect(!isRelevantChange(path, gitDir: git), "\(path)")
    }
  }

  @Test func aBurstOfFileChangesIsOneCallAfterTheQuietPeriod() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    let (watcher, counter) = try await started(repo, debounce: 1)
    defer { watcher.stop() }
    for i in 0..<20 { try repo.write("burst/\(i).txt", "x\n") }
    try await waitForCalls(counter, above: 0)
    try await Task.sleep(for: .milliseconds(1500))
    #expect(counter.value == 1)
  }

  @Test func gitAddCommitAndBranchSwitchesAreSeenButReadingIsNot() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    let (watcher, counter) = try await started(repo)
    defer { watcher.stop() }
    _ = try await readStatus(repo.git)
    _ = try await readGraph(repo.git, filter: GraphFilter(), limit: 10)
    try await Task.sleep(for: .milliseconds(700))
    #expect(counter.value == 0, "reading the repository made events")
    try repo.write("a.txt", "x\n")
    try await stage(repo.git, paths: ["a.txt"])
    try await waitForCalls(counter, above: 0)
    let afterStage = counter.value
    #expect(afterStage >= 1)
    try await commit(repo.git, message: "Add a", amend: false)
    try await waitForCalls(counter, above: afterStage)
    #expect(counter.value > afterStage)
    let afterCommit = counter.value
    try await repo.sh("checkout", "-q", "-b", "topic")
    try await waitForCalls(counter, above: afterCommit)
    #expect(counter.value > afterCommit)
  }

  @Test func stoppingEndsTheCalls() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    let (watcher, counter) = try await started(repo)
    watcher.stop()
    try repo.write("later.txt", "x\n")
    try await Task.sleep(for: .milliseconds(700))
    #expect(counter.value == 0)
  }

  @Test func aSubfolderOfTheRepositoryFindsTheSameWorkTree() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "deep/er/a.txt", text: "x\n")
    let inner = GitRunner(cwd: repo.path + "/deep/er", extraEnv: FixtureRepo.env)
    let counter = Counter()
    let watcher = try #require(await RepoWatcher.watch(inner) { counter.tick() })
    defer { watcher.stop() }
    try await Task.sleep(for: .milliseconds(400))
    try repo.write("top.txt", "x\n")
    try await waitForCalls(counter, above: 0)
    #expect(counter.value >= 1)
  }
}

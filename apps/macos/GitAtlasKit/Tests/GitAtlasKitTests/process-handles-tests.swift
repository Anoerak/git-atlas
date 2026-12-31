import Foundation
import Testing
@testable import GitAtlasKit

private func openPipes() -> Int {
  (0..<20_000).filter { fd in
    var info = stat()
    return fstat(Int32(fd), &info) == 0 && info.st_mode & S_IFMT == S_IFIFO
  }.count
}

// The pipes left open by 100 calls. Each test has a process of its own, so that no other test is counted.
private func left(after call: () async throws -> Void) async throws -> Int {
  let before = openPipes()
  for _ in 0..<100 { try await call() }
  try await Task.sleep(for: .milliseconds(300))
  return openPipes() - before
}

@Suite struct ProcessHandleTests {
  @Test func runningGitLeavesNoPipeOpen() async {
    await #expect(processExitsWith: .success) {
      let repo = try await FixtureRepo()
      try await repo.commit("one")
      let runs = try await left { _ = try await repo.git.run(["rev-parse", "HEAD"]) }
      #expect(runs < 20)
      let withInput = try await left { _ = try await repo.git.run(["hash-object", "--stdin"], stdin: "text\n") }
      #expect(withInput < 20)
      let probes = try await left { _ = await repo.git.probe(["rev-parse", "--verify", "nothing"]) }
      #expect(probes < 20)
    }
  }

  @Test func readingLineByLineLeavesNoPipeOpen() async {
    await #expect(processExitsWith: .success) {
      let repo = try await FixtureRepo()
      try await repo.commit("one")
      let lines = try await left { try await repo.git.eachLine(["rev-parse", "HEAD"]) { _ in } }
      #expect(lines < 20)
    }
  }

  // A repository whose folder has gone is asked again at every refresh.
  @Test func aLaunchThatFailsLeavesNoPipeOpen() async {
    await #expect(processExitsWith: .success) {
      let gone = GitRunner(cwd: "/nonexistent/folder")
      let refused = try await left { _ = await gone.probe(["status"]) }
      #expect(refused < 20)
      let refusedLines = try await left { try? await gone.eachLine(["status"]) { _ in } }
      #expect(refusedLines < 20)
    }
  }
}

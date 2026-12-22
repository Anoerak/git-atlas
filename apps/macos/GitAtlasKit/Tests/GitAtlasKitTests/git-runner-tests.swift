import Foundation
import Testing
@testable import GitAtlasKit

struct GitRunnerTests {
  // A run holds no thread while it waits. With a blocked thread per call, a few dozen at once used up the dispatch pool and every
  // call waited for readers that could never start.
  @Test(.timeLimit(.minutes(1))) func manyCallsAtOnceAllFinish() async throws {
    let git = GitRunner(cwd: NSTemporaryDirectory())
    let versions = await withTaskGroup(of: String?.self) { group in
      for _ in 0..<150 { group.addTask { await git.probe(["--version"]) } }
      var found: [String?] = []
      for await version in group { found.append(version) }
      return found
    }
    #expect(versions.count == 150)
    #expect(versions.allSatisfy { $0?.hasPrefix("git version") == true })
  }

  @Test(.timeLimit(.minutes(1))) func stdinIsDeliveredAndOutputReturned() async throws {
    let cat = GitRunner(cwd: NSTemporaryDirectory(), binary: "/bin/cat")
    #expect(try await cat.run([], stdin: "hello\nworld\n") == "hello\nworld\n")
    // More than a pipe buffer holds, written while the child reads and echoes it back.
    let big = String(repeating: "0123456789abcdef", count: 200_000)
    #expect(try await cat.run([], stdin: big).count == big.count)
  }

  // `true` exits at once without reading its input, so the write meets a closed pipe. That must come back as an error to ignore, not as
  // SIGPIPE, which ends the whole process (the app, in real use).
  @Test(.timeLimit(.minutes(1))) func aCommandThatExitsBeforeReadingItsInputDoesNotEndTheProcess() async throws {
    let quit = GitRunner(cwd: NSTemporaryDirectory(), binary: "/usr/bin/true")
    let big = String(repeating: "0123456789abcdef", count: 200_000)
    for _ in 0..<20 { _ = try await quit.run([], stdin: big) }
  }

  @Test(.timeLimit(.minutes(1))) func aFailureKeepsWhatWasSaid() async throws {
    let git = GitRunner(cwd: NSTemporaryDirectory())
    let error = await refusedWithGitError { _ = try await git.run(["not-a-command"]) }
    #expect(error?.code == 1 || error?.code == 128)
    #expect(error?.stderr.contains("not a git command") == true)
  }

  @Test(.timeLimit(.minutes(1))) func theTimeoutStopsTheProcess() async throws {
    let sleep = GitRunner(cwd: NSTemporaryDirectory(), binary: "/bin/sleep")
    let started = Date()
    let error = await refusedWithGitError { _ = try await sleep.run(["30"], timeout: 0.4) }
    #expect(error != nil)
    #expect(Date().timeIntervalSince(started) < 10)
  }

  @Test(.timeLimit(.minutes(1))) func cancellingTheTaskStopsTheProcess() async throws {
    let sleep = GitRunner(cwd: NSTemporaryDirectory(), binary: "/bin/sleep")
    let started = Date()
    let task = Task { try await sleep.run(["30"], timeout: 0) }
    try await Task.sleep(for: .milliseconds(300))
    task.cancel()
    _ = try? await task.value
    #expect(Date().timeIntervalSince(started) < 10)
  }

  @Test(.timeLimit(.minutes(1))) func aMissingProgramThrowsInsteadOfWaiting() async throws {
    let none = GitRunner(cwd: NSTemporaryDirectory(), binary: "/nonexistent/program")
    do {
      _ = try await none.run([])
      Issue.record("expected a throw")
    } catch {
      #expect(!(error is GitError))
    }
  }
}

private func refusedWithGitError(_ work: () async throws -> Void) async -> GitError? {
  do { try await work() } catch let error as GitError { return error } catch { return nil }
  return nil
}

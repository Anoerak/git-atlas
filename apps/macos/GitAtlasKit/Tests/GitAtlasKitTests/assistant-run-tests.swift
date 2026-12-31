import Foundation
import Testing
@testable import GitAtlasKit

// A stand-in for the command line tool: a script that records how it was called and answers as the test says.
private func copilot(_ path: String, model: String = "") -> AssistConfig { AssistConfig(provider: .copilot, toolPath: path, model: model) }

private func fake(_ body: String) throws -> (path: String, folder: String) {
  let folder = (NSTemporaryDirectory() as NSString).appendingPathComponent("fake-copilot-\(UUID().uuidString)")
  try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
  let path = (folder as NSString).appendingPathComponent("copilot")
  try ("#!/bin/bash\n" + body).write(toFile: path, atomically: true, encoding: .utf8)
  try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: path)
  return (path, folder)
}

struct AssistantRunTests {
  @Test func theReplyIsCleanedAndTheRunIsLockedDown() async throws {
    let (path, folder) = try fake(#"""
      printf '%s\n' "$@" > "$(dirname "$0")/args.txt"
      echo "$COPILOT_HOME" > "$(dirname "$0")/home.txt"
      pwd > "$(dirname "$0")/cwd.txt"
      ls -A . | wc -l > "$(dirname "$0")/files.txt"
      printf '```\nAdd the limiter\n\nWith a body\n```\n\n'
      """#)
    defer { try? FileManager.default.removeItem(atPath: folder) }
    let message = try await runAssistant(prompt: "PROMPT TEXT", config: copilot(path, model: "gpt-x"))
    #expect(message == "Add the limiter\n\nWith a body")
    let args = try String(contentsOfFile: folder + "/args.txt", encoding: .utf8).split(separator: "\n").map(String.init)
    #expect(Array(args.prefix(3)) == ["-p", "PROMPT TEXT", "-s"])
    for flag in ["--no-ask-user", "--deny-tool=shell", "--deny-tool=write", "--deny-tool=read", "--deny-tool=url", "--deny-tool=memory", "--available-tools=get_context_remaining", "--disable-client-telemetry"] {
      #expect(args.contains(flag), "\(flag)")
    }
    #expect(Array(args.suffix(2)) == ["--model", "gpt-x"])
    let home = try String(contentsOfFile: folder + "/home.txt", encoding: .utf8).trimmingCharacters(in: .whitespacesAndNewlines)
    #expect(home.contains("gitatlas-assist-") && !FileManager.default.fileExists(atPath: home), "the state folder is gone")
    #expect(try String(contentsOfFile: folder + "/files.txt", encoding: .utf8).trimmingCharacters(in: .whitespacesAndNewlines) == "0", "the working folder is empty")
  }

  @Test func noModelMeansNoModelFlag() async throws {
    let (path, folder) = try fake("printf '%s\\n' \"$@\" > \"$(dirname \"$0\")/args.txt\"\necho hi")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    _ = try await runAssistant(prompt: "p", config: copilot(path))
    #expect(!(try String(contentsOfFile: folder + "/args.txt", encoding: .utf8)).contains("--model"))
  }

  @Test func aFailureCarriesWhatTheToolSaid() async throws {
    let (path, folder) = try fake("echo 'Error: Model \"x\" is not available.' >&2\nexit 1")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    await #expect(throws: AssistError.failed("Error: Model \"x\" is not available.")) { try await runAssistant(prompt: "p", config: copilot(path)) }
  }

  @Test func anEmptyReplyAndASlowRunAreReported() async throws {
    let (quiet, quietFolder) = try fake("printf '\\n\\n'")
    let (slow, slowFolder) = try fake("sleep 30")
    defer { for item in [quietFolder, slowFolder] { try? FileManager.default.removeItem(atPath: item) } }
    await #expect(throws: AssistError.empty("Copilot")) { try await runAssistant(prompt: "p", config: copilot(quiet)) }
    let started = Date()
    await #expect(throws: AssistError.timedOut("Copilot")) { try await runAssistant(prompt: "p", config: copilot(slow), timeout: 1) }
    #expect(Date().timeIntervalSince(started) < 10)
  }

  // The tool can exit before its reply has been read, and a process it started can hold the pipe open after it.
  @Test func theReplyIsReadToItsEndButNotWaitedForForever() async throws {
    let (late, lateFolder) = try fake("(sleep 0.5; echo last) &\necho first")
    let (held, heldFolder) = try fake("sleep 30 &\necho hi")
    defer { for item in [lateFolder, heldFolder] { try? FileManager.default.removeItem(atPath: item) } }
    // A limit that a busy machine does not reach, so that only the end of the pipe ends this wait.
    #expect(try await runAssistant(prompt: "p", config: copilot(late), drainLimit: 60).hasSuffix("last"))
    let started = Date()
    #expect(try await runAssistant(prompt: "p", config: copilot(held)) == "hi")
    #expect(Date().timeIntervalSince(started) < 20)
  }

  @Test func theToolIsFoundAtACustomPathOrOnPath() throws {
    let (path, folder) = try fake("echo hi")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    #expect(findTool("copilot", custom: path) == path)
    #expect(findTool("copilot", custom: "/nonexistent/copilot") == nil)
    #expect(throws: AssistError.notInstalled("GitHub Copilot was not found: there is nothing to run at /nonexistent/copilot. Check the path in Settings.")) {
      try assistantProgram(copilot("/nonexistent/copilot"))
    }
  }

  @Test func eachToolIsKeptToTextAsFarAsItAllows() {
    let claude = assistCall(.claude, prompt: "P", model: " sonnet ")
    #expect(claude?.input == "P" && claude?.arguments == ["-p", "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--model", "sonnet"])
    let codex = assistCall(.openai, prompt: "P", model: "m")
    #expect(codex?.input == nil && codex?.arguments == ["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral", "--model", "m", "P"])
    #expect(assistCall(.gemini, prompt: "P", model: "flash")?.arguments == ["-p", "P", "-m", "flash"])
    #expect(assistCall(.gemini, prompt: "P", model: "")?.arguments == ["-p", "P"])
    #expect(assistCall(.custom, prompt: "P", model: "m") == nil)
    #expect(AssistProvider(saved: "") == .copilot && AssistProvider(saved: "nonsense") == .copilot && AssistProvider(saved: "claude") == .claude)
  }

  @Test func anOlderCopilotIsRunWithoutTheFlagItDoesNotKnow() async throws {
    let (path, folder) = try fake(#"""
      echo run >> "$(dirname "$0")/runs.txt"
      for flag in "$@"; do
        [ "$flag" = --disable-client-telemetry ] && { echo "error: unknown option '--disable-client-telemetry'" >&2; exit 1; }
      done
      echo answer
      """#)
    defer { try? FileManager.default.removeItem(atPath: folder) }
    #expect(try await runAssistant(prompt: "p", config: copilot(path)) == "answer")
    #expect(try String(contentsOfFile: folder + "/runs.txt", encoding: .utf8) == "run\nrun\n")
  }

  @Test func aCommandOfOnesOwnGetsThePromptOnItsInput() async throws {
    let (path, folder) = try fake("echo \"$1\"; cat")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    let config = AssistConfig(provider: .custom, command: "'\(path)' \"two words\"")
    #expect(try await runAssistant(prompt: "the prompt", config: config) == "two words\nthe prompt")
    #expect(try splitCommand("a 'b c' \"d \\\"e\\\"\" f\\ g ''") == ["a", "b c", "d \"e\"", "f g", ""])
    #expect(throws: AssistError.self) { try splitCommand("a 'b") }
    await #expect(throws: AssistError.notInstalled("Set the command in Settings first.")) { try await runAssistant(prompt: "p", config: AssistConfig(provider: .custom)) }
  }

  @Test func aToolThatDoesNotReadItsInputDoesNotEndTheApp() async throws {
    let (path, folder) = try fake("echo done")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    let long = String(repeating: "x", count: 1_000_000)
    #expect(try await runAssistant(prompt: long, config: AssistConfig(provider: .claude, toolPath: path)) == "done")
  }

  @Test func aScriptFindsItsInterpreterBesideIt() async throws {
    let (path, folder) = try fake("echo \"$PATH\"")
    defer { try? FileManager.default.removeItem(atPath: folder) }
    let reply = try await runAssistant(prompt: "p", config: copilot(path), environment: ["PATH": "/bin"])
    #expect(reply.hasPrefix(folder + ":/opt/homebrew/bin:") && reply.hasSuffix(":/bin"))
  }

  @Test func theJobHoldsTheStagedDiffAndLeavesLockFilesOut() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    try repo.write("a.txt", "a\nchanged\n")
    try repo.write("package-lock.json", "{}\n")
    try await repo.sh("add", "-A")
    let job = try await prepareCommitMessage(repo.git, amend: false)
    #expect(job.prompt.contains("+changed"))
    #expect(job.prompt.contains("M a.txt"))
    #expect(job.prompt.contains("A package-lock.json (changes not shown)"))
    #expect(!job.prompt.contains("{}"))
    #expect(job.consent.contains("the changes of 1 staged file"))
    #expect(job.consent.contains("1 file left out: lock files and minified files."))
    #expect(job.consent.hasSuffix("Nothing else leaves your computer."))
  }

  @Test func nothingStagedAndOnlyLockFilesAreRefusedInWords() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    await #expect(throws: CommitMessageBlock(message: "Nothing is staged. Stage some changes first.")) { try await prepareCommitMessage(repo.git, amend: false) }
    try repo.write("yarn.lock", "x\n")
    try await repo.sh("add", "-A")
    await #expect(throws: CommitMessageBlock(message: "Git Atlas does not send lock files and minified files, and that is all that is staged. Write this message yourself.")) {
      try await prepareCommitMessage(repo.git, amend: false)
    }
  }
}

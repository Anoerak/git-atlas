import Foundation

public struct GitError: Error, Sendable {
  public let args: [String]
  public let stderr: String
  public let stdout: String
  public let code: Int32

  // The line that says what went wrong, with a hook's report or git's own error.
  public var message: String {
    let said = gitMessage(stderr)
    if !said.isEmpty { return said }
    let outSaid = gitMessage(stdout)
    return outSaid.isEmpty ? String(localized: "git \(args.first ?? "") failed", bundle: .module) : outSaid
  }

  // Everything git and its hooks printed, as a terminal would have shown it.
  public var output: String {
    cleanOutput([stderr, stdout].filter { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }.joined(separator: "\n"))
  }
}

public struct GitRunner: Sendable {
  static let maxOutputBytes = 64 * 1024 * 1024
  public static let defaultTimeout: TimeInterval = 60

  public let cwd: String
  public let binary: String
  private let env: [String: String]

  // GIT_OPTIONAL_LOCKS keeps reads from writing the index, which a file watcher would see as a change.
  public init(cwd: String, binary: String = "/usr/bin/git", extraEnv: [String: String] = [:]) {
    self.cwd = cwd
    self.binary = binary
    var merged = ProcessInfo.processInfo.environment.merging(extraEnv) { $1 }
    merged["GIT_OPTIONAL_LOCKS"] = "0"
    merged["GIT_EDITOR"] = "true"
    merged["GIT_TERMINAL_PROMPT"] = "0"
    env = merged
  }

  // timeout 0 disables it, for operations that wait on the network or a hook. `env` is added for this one command.
  public func run(_ args: [String], stdin: String? = nil, timeout: TimeInterval = defaultTimeout, env extra: [String: String] = [:]) async throws -> String {
    let child = Child()
    child.process.executableURL = URL(fileURLWithPath: binary)
    child.process.arguments = args
    child.process.currentDirectoryURL = URL(fileURLWithPath: cwd)
    child.process.environment = extra.isEmpty ? env : env.merging(extra) { $1 }
    let (code, out, err) = try await withTaskCancellationHandler {
      try await withCheckedThrowingContinuation { continuation in
        Execution(child, limit: GitRunner.maxOutputBytes) { continuation.resume(with: $0) }.start(stdin: stdin, timeout: timeout)
      }
    } onCancel: { child.stop() }
    guard code == 0 else { throw GitError(args: args, stderr: err, stdout: out, code: code) }
    return out
  }

  // Resolves to nil instead of throwing, for probes where failure is an answer.
  public func probe(_ args: [String]) async -> String? { try? await run(args) }
}

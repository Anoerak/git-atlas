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
    let (code, data, err) = try await execute(args, input: stdin.map { Data($0.utf8) }, timeout: timeout, limit: GitRunner.maxOutputBytes, env: extra)
    let out = String(decoding: data, as: UTF8.self)
    guard code == 0 else { throw GitError(args: args, stderr: err, stdout: out, code: code) }
    return out
  }

  // Hands over the output line by line as it comes, for output too large to hold. Lines are cut at `longest`. Cancelling the
  // task stops git.
  func eachLine(_ args: [String], env extra: [String: String] = [:], longest: Int = 1 << 20, _ body: @escaping @Sendable ([UInt8]) -> Void) async throws {
    try Task.checkCancellation()
    let child = Child()
    let pipe = Pipe()
    child.process.executableURL = URL(fileURLWithPath: binary)
    child.process.arguments = args
    child.process.currentDirectoryURL = URL(fileURLWithPath: cwd)
    child.process.environment = env.merging(extra) { $1 }
    child.process.standardOutput = pipe
    child.process.standardError = FileHandle.nullDevice
    child.process.standardInput = FileHandle.nullDevice
    try child.process.run()
    await withTaskCancellationHandler {
      await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
        // Reading blocks, so it has a thread of its own.
        Thread.detachNewThread {
          var lines = LineSplitter(longest: longest)
          while case let chunk = pipe.fileHandleForReading.availableData, !chunk.isEmpty { lines.take(chunk, body) }
          lines.finish(body)
          try? pipe.fileHandleForReading.close()
          child.process.waitUntilExit()
          continuation.resume()
        }
      }
    } onCancel: { child.stop() }
    try Task.checkCancellation()
    let code = child.process.terminationStatus
    guard code == 0 else { throw GitError(args: args, stderr: "", stdout: "", code: code) }
  }

  // Bytes in and out, for git's object formats. No limit: the objects of a whole history are held at once.
  func data(_ args: [String], input: Data, env extra: [String: String] = [:]) async throws -> Data {
    try Task.checkCancellation()
    let (code, out, err) = try await execute(args, input: input, timeout: 0, limit: .max, env: extra)
    try Task.checkCancellation()
    guard code == 0 else { throw GitError(args: args, stderr: err, stdout: "", code: code) }
    return out
  }

  private func execute(_ args: [String], input: Data?, timeout: TimeInterval, limit: Int, env extra: [String: String]) async throws -> (Int32, Data, String) {
    let child = Child()
    child.process.executableURL = URL(fileURLWithPath: binary)
    child.process.arguments = args
    child.process.currentDirectoryURL = URL(fileURLWithPath: cwd)
    child.process.environment = extra.isEmpty ? env : env.merging(extra) { $1 }
    return try await withTaskCancellationHandler {
      try await withCheckedThrowingContinuation { continuation in
        Execution(child, limit: limit) { continuation.resume(with: $0) }.start(stdin: input, timeout: timeout)
      }
    } onCancel: { child.stop() }
  }

  // Resolves to nil instead of throwing, for probes where failure is an answer.
  public func probe(_ args: [String]) async -> String? { try? await run(args) }
}

struct LineSplitter {
  let longest: Int
  private var held: [UInt8] = []

  init(longest: Int) { self.longest = longest }

  mutating func take(_ chunk: Data, _ body: ([UInt8]) -> Void) {
    let bytes = [UInt8](chunk)
    var start = 0
    while let end = bytes[start...].firstIndex(of: 10) {
      keep(bytes[start..<end])
      body(held)
      held.removeAll(keepingCapacity: true)
      start = end + 1
    }
    keep(bytes[start...])
  }

  // The last line, when the output does not end with one.
  mutating func finish(_ body: ([UInt8]) -> Void) {
    if !held.isEmpty { body(held) }
    held = []
  }

  private mutating func keep(_ part: ArraySlice<UInt8>) { held += part.prefix(max(0, longest - held.count)) }
}

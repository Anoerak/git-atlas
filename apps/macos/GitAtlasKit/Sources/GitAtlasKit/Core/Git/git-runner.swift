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
    return outSaid.isEmpty ? "git \(args.first ?? "") failed" : outSaid
  }

  // Everything git and its hooks printed, as a terminal would have shown it.
  public var output: String {
    cleanOutput([stderr, stdout].filter { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }.joined(separator: "\n"))
  }
}

// Timeouts need a serial queue of their own. A global queue gets no thread while Swift tasks are queued up, so a timeout set there
// waits for the whole backlog.
let processTimeouts = DispatchQueue(label: "git-atlas.process-timeouts")

private final class Child: @unchecked Sendable {
  let process = Process()
  func stop() { if process.isRunning { process.terminate() } }
}

// One run of a process. No thread waits for it: the output is read by handlers that run when there is data, and the caller resumes once the
// process has exited and both pipes have reached their end. A thread blocked per call used up the dispatch pool under load, and the
// readers then never got to run (a full test run hung on it).
private final class Execution: @unchecked Sendable {
  private let child: Child
  private let lock = NSLock()
  private var out = Data(), err = Data()
  // The exit, the end of the output and the end of the error output.
  private var remaining = 3
  private var timer: DispatchWorkItem?
  private var resume: ((Result<(Int32, String, String), Error>) -> Void)?

  init(_ child: Child, resume: @escaping (Result<(Int32, String, String), Error>) -> Void) {
    self.child = child
    self.resume = resume
  }

  func start(stdin: String?, timeout: TimeInterval) {
    let process = child.process
    let outPipe = Pipe(), errPipe = Pipe(), inPipe = Pipe()
    process.standardOutput = outPipe
    process.standardError = errPipe
    process.standardInput = inPipe
    process.terminationHandler = { [self] _ in oneDone() }
    do { try process.run() } catch {
      process.terminationHandler = nil
      finish(.failure(error))
      return
    }
    read(outPipe.fileHandleForReading, isError: false)
    read(errPipe.fileHandleForReading, isError: true)
    let input = inPipe.fileHandleForWriting
    // A git that exits before it reads its input must make the write fail with EPIPE, not end this process with SIGPIPE.
    _ = fcntl(input.fileDescriptor, F_SETNOSIGPIPE, 1)
    if let stdin {
      // A queue for this write alone: it blocks while git reads, and a global queue could hold it back until after the timeout.
      DispatchQueue(label: "git-atlas.process-stdin").async {
        try? input.write(contentsOf: Data(stdin.utf8))
        try? input.close()
      }
    } else {
      try? input.close()
    }
    if timeout > 0 {
      let item = DispatchWorkItem { [child] in child.stop() }
      lock.withLock { timer = item }
      processTimeouts.asyncAfter(deadline: .now() + timeout, execute: item)
    }
  }

  private func read(_ handle: FileHandle, isError: Bool) {
    handle.readabilityHandler = { [self] handle in
      let chunk = handle.availableData
      if chunk.isEmpty {
        handle.readabilityHandler = nil
        oneDone()
      } else {
        append(chunk, isError: isError)
      }
    }
  }

  private func append(_ chunk: Data, isError: Bool) {
    let tooMuch = lock.withLock { () -> Bool in
      if isError { err.append(chunk) } else { out.append(chunk) }
      return out.count > GitRunner.maxOutputBytes
    }
    if tooMuch { child.stop() }
  }

  private func oneDone() {
    let finished = lock.withLock { () -> Bool in
      remaining -= 1
      return remaining == 0
    }
    if finished {
      child.process.terminationHandler = nil
      let (stdout, stderr) = lock.withLock { (String(decoding: out, as: UTF8.self), String(decoding: err, as: UTF8.self)) }
      finish(.success((child.process.terminationStatus, stdout, stderr)))
    }
  }

  private func finish(_ result: Result<(Int32, String, String), Error>) {
    let (done, pending) = lock.withLock { () -> (((Result<(Int32, String, String), Error>) -> Void)?, DispatchWorkItem?) in
      defer { resume = nil; timer = nil }
      return (resume, timer)
    }
    pending?.cancel()
    done?(result)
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
        Execution(child) { continuation.resume(with: $0) }.start(stdin: stdin, timeout: timeout)
      }
    } onCancel: { child.stop() }
    guard code == 0 else { throw GitError(args: args, stderr: err, stdout: out, code: code) }
    return out
  }

  // Resolves to nil instead of throwing, for probes where failure is an answer.
  public func probe(_ args: [String]) async -> String? { try? await run(args) }
}

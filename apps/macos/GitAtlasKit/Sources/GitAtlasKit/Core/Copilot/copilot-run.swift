import Foundation

public enum CopilotError: Error, Sendable, Equatable {
  case notInstalled
  case failed(String)
  case timedOut
  case empty

  public var message: String {
    switch self {
    case .notInstalled: "The Copilot command line tool was not found. Install it (brew install --cask copilot-cli), sign in with `copilot login` in a terminal, or set its path in Settings."
    case .failed(let text): text
    case .timedOut: "Copilot took too long to answer. Try again."
    case .empty: "Copilot sent no message. Try again."
    }
  }
}

// The command line tool: the path the person set, else the usual places and then the folders of PATH (an app started from the Dock has a short PATH).
public func findCopilot(custom: String = "", environment: [String: String] = ProcessInfo.processInfo.environment) -> String? {
  let manager = FileManager.default
  let home = NSHomeDirectory()
  let trimmed = custom.trimmingCharacters(in: .whitespaces)
  if !trimmed.isEmpty { return manager.isExecutableFile(atPath: trimmed) ? trimmed : nil }
  let usual = ["/opt/homebrew/bin", "/usr/local/bin", "\(home)/.local/bin", "\(home)/bin", "/usr/bin"]
  let onPath = (environment["PATH"] ?? "").split(separator: ":").map(String.init)
  for folder in usual + onPath {
    let path = "\(folder)/copilot"
    if manager.isExecutableFile(atPath: path) { return path }
  }
  return nil
}

// Flags that fit a text only run: no questions, no tools that read or write, no telemetry, no custom instructions or MCP servers.
func copilotArguments(prompt: String, model: String) -> [String] {
  var args = [
    "-p", prompt, "-s", "--no-ask-user", "--no-custom-instructions", "--no-auto-update", "--no-color", "--disable-builtin-mcps", "--disable-client-telemetry",
    "--available-tools=get_context_remaining", "--deny-tool=shell", "--deny-tool=write", "--deny-tool=read", "--deny-tool=url", "--deny-tool=memory",
  ]
  let model = model.trimmingCharacters(in: .whitespaces)
  if !model.isEmpty { args += ["--model", model] }
  return args
}

private final class Output: @unchecked Sendable {
  private let lock = NSLock()
  private var out = Data()
  private var err = Data()
  private var timedOut = false
  func add(_ data: Data, error: Bool) { lock.withLock { if error { err.append(data) } else { out.append(data) } } }
  func markTimedOut() { lock.withLock { timedOut = true } }
  var snapshot: (out: String, err: String, timedOut: Bool) {
    lock.withLock { (String(decoding: out, as: UTF8.self), String(decoding: err, as: UTF8.self), timedOut) }
  }
}

// Runs one prompt through the tool and returns the cleaned message. The tool keeps a session history on disk, so every run gets its own state
// folder and an empty working folder, both deleted afterwards: nothing of the prompt stays behind and no repository file is in reach.
public func runCopilot(prompt: String, model: String = "", executable: String, timeout: TimeInterval = 120, drainLimit: TimeInterval = 5) async throws -> String {
  let manager = FileManager.default
  let root = (NSTemporaryDirectory() as NSString).appendingPathComponent("gitatlas-copilot-\(UUID().uuidString)")
  let work = (root as NSString).appendingPathComponent("work")
  let state = (root as NSString).appendingPathComponent("home")
  try manager.createDirectory(atPath: work, withIntermediateDirectories: true)
  try manager.createDirectory(atPath: state, withIntermediateDirectories: true)
  defer { try? manager.removeItem(atPath: root) }

  let process = Process()
  process.executableURL = URL(fileURLWithPath: executable)
  process.arguments = copilotArguments(prompt: prompt, model: model)
  process.currentDirectoryURL = URL(fileURLWithPath: work)
  process.environment = ProcessInfo.processInfo.environment.merging(["COPILOT_HOME": state, "NO_COLOR": "1"]) { $1 }
  process.standardInput = FileHandle.nullDevice
  let outPipe = Pipe()
  let errPipe = Pipe()
  process.standardOutput = outPipe
  process.standardError = errPipe
  let output = Output()
  // Signalled by each pipe when it reaches its end.
  let ended = DispatchSemaphore(value: 0)
  for (pipe, isError) in [(outPipe, false), (errPipe, true)] {
    pipe.fileHandleForReading.readabilityHandler = { handle in
      let data = handle.availableData
      if data.isEmpty {
        handle.readabilityHandler = nil
        ended.signal()
      } else {
        output.add(data, error: isError)
      }
    }
  }

  let status: Int32 = try await withTaskCancellationHandler {
    try await withCheckedThrowingContinuation { continuation in
      process.terminationHandler = { finished in
        // The reply can still be in a pipe when the tool exits. A process it started may hold one open, so the wait has a limit.
        let limit = DispatchTime.now() + drainLimit
        for _ in 0..<2 { _ = ended.wait(timeout: limit) }
        continuation.resume(returning: finished.terminationStatus)
      }
      do { try process.run() } catch { continuation.resume(throwing: CopilotError.failed("Could not start Copilot: \(error.localizedDescription)")) }
      processTimeouts.asyncAfter(deadline: .now() + timeout) {
        if process.isRunning {
          output.markTimedOut()
          process.terminate()
        }
      }
    }
  } onCancel: {
    if process.isRunning { process.terminate() }
  }
  outPipe.fileHandleForReading.readabilityHandler = nil
  errPipe.fileHandleForReading.readabilityHandler = nil
  try Task.checkCancellation()
  let (text, errorText, timedOut) = output.snapshot
  if timedOut { throw CopilotError.timedOut }
  if status != 0 {
    let said = errorText.split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }.joined(separator: " ")
    throw CopilotError.failed(said.isEmpty ? "Copilot stopped with status \(status). Run `copilot login` in a terminal if you are not signed in." : said)
  }
  let message = cleanCommitMessage(text)
  if message.isEmpty { throw CopilotError.empty }
  return message
}

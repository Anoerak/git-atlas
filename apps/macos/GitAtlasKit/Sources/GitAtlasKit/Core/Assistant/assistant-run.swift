import Foundation

public enum AssistError: Error, Sendable, Equatable {
  case notInstalled(String)
  case failed(String)
  case timedOut(String)
  case empty(String)

  public var message: String {
    switch self {
    case .notInstalled(let text), .failed(let text): text
    case .timedOut(let who): String(localized: "\(who) took too long to answer. Try again.", bundle: .module)
    case .empty(let who): String(localized: "\(who) sent no answer. Try again.", bundle: .module)
    }
  }
}

private func toolFolders() -> [String] {
  ["/opt/homebrew/bin", "/usr/local/bin", "\(NSHomeDirectory())/.local/bin", "\(NSHomeDirectory())/bin", "/usr/bin"]
}

// The tool: the path the person set, else the usual places and then the folders of PATH (an app started from the Dock has a short PATH).
public func findTool(_ name: String, custom: String = "", environment: [String: String] = ProcessInfo.processInfo.environment) -> String? {
  let manager = FileManager.default
  let trimmed = (custom.trimmingCharacters(in: .whitespaces) as NSString).expandingTildeInPath
  if !trimmed.isEmpty { return manager.isExecutableFile(atPath: trimmed) ? trimmed : nil }
  let onPath = (environment["PATH"] ?? "").split(separator: ":").map(String.init)
  return (toolFolders() + onPath).map { "\($0)/\(name)" }.first { manager.isExecutableFile(atPath: $0) }
}

// A command line as words, the way a shell reads quotes and backslashes, with nothing expanded and no shell started.
public func splitCommand(_ text: String) throws -> [String] {
  var words: [String] = []
  var word = ""
  var started = false
  var quote: Character?
  var rest = text.makeIterator()
  func escaped() throws -> Character {
    guard let next = rest.next() else { throw AssistError.failed(String(localized: "The command ends with a backslash.", bundle: .module)) }
    return next
  }
  while let character = rest.next() {
    if let open = quote {
      if character == open {
        quote = nil
      } else if open == "\"" && character == "\\" {
        let next = try escaped()
        if !"\"\\$`".contains(next) { word.append("\\") }
        word.append(next)
      } else {
        word.append(character)
      }
    } else if character == "'" || character == "\"" {
      quote = character
      started = true
    } else if character == "\\" {
      word.append(try escaped())
      started = true
    } else if character.isWhitespace {
      if started { words.append(word) }
      word = ""
      started = false
    } else {
      word.append(character)
      started = true
    }
  }
  if quote != nil { throw AssistError.failed(String(localized: "The command has a quote that is never closed.", bundle: .module)) }
  if started { words.append(word) }
  return words
}

// The program a run would start, with the words of a command of the person's own. It says what is missing before anything is
// asked or sent.
@discardableResult
public func assistantProgram(_ config: AssistConfig, environment: [String: String] = ProcessInfo.processInfo.environment) throws -> (path: String, words: [String]) {
  let provider = config.provider
  if let name = provider.tool {
    let set = config.toolPath.trimmingCharacters(in: .whitespaces)
    guard let found = findTool(name, custom: set, environment: environment) else {
      let why = set.isEmpty ? String(localized: "there is no `\(name)` in the usual folders or in PATH. Install it and sign in, or set its path in Settings.", bundle: .module) : String(localized: "there is nothing to run at \(set). Check the path in Settings.", bundle: .module)
      throw AssistError.notInstalled(String(localized: "\(provider.product) was not found: \(why)", bundle: .module))
    }
    return (found, [])
  }
  let words = try splitCommand(config.command)
  guard let first = words.first else { throw AssistError.notInstalled(String(localized: "Set the command in Settings first.", bundle: .module)) }
  guard let found = findTool(first, custom: first.contains("/") ? first : "", environment: environment) else { throw AssistError.notInstalled(String(localized: "The command \(first) was not found. Check it in Settings.", bundle: .module)) }
  return (found, Array(words.dropFirst()))
}

// Copilot knows this one from 1.0.100. An older release refuses the whole run over it, before anything is sent.
private let telemetryFlag = "--disable-client-telemetry"

// Flags that keep a run to text, and what goes to the tool's input. Nil for a command of the person's own, which is run as written.
func assistCall(_ provider: AssistProvider, prompt: String, model: String) -> (arguments: [String], input: String?)? {
  let model = model.trimmingCharacters(in: .whitespaces)
  let chosen = model.isEmpty ? [] : [provider == .gemini ? "-m" : "--model", model]
  switch provider {
  case .copilot:
    // No questions, no tools that read or write, no telemetry, no custom instructions or MCP servers.
    return ([
      "-p", prompt, "-s", "--no-ask-user", "--no-custom-instructions", "--no-auto-update", "--no-color", "--disable-builtin-mcps", telemetryFlag,
      "--log-level", "none", "--available-tools=get_context_remaining", "--deny-tool=shell", "--deny-tool=write", "--deny-tool=read", "--deny-tool=url", "--deny-tool=memory",
    ] + chosen, nil)
  case .claude:
    // Every built-in tool off (an empty list), no MCP server, no skill and no saved session.
    return (["-p", "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"] + chosen, prompt)
  case .openai:
    return (["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral"] + chosen + [prompt], nil)
  case .gemini:
    return (["-p", prompt] + chosen, nil)
  case .custom:
    return nil
  }
}

// What the system takes as arguments is 1 MB with the environment.
private let argumentLimit = 500_000
private let replyLimit = 1 << 20

// Runs one prompt through the chosen tool and returns the cleaned reply. Every run gets an empty working folder, deleted
// afterwards, so that no file of a repository is in reach.
public func runAssistant(
  prompt: String, config: AssistConfig, timeout: TimeInterval = 120, drainLimit: TimeInterval = 5,
  environment: [String: String] = ProcessInfo.processInfo.environment
) async throws -> String {
  let provider = config.provider
  let (program, words) = try assistantProgram(config, environment: environment)
  let call = assistCall(provider, prompt: prompt, model: config.model)
  if let call, call.input == nil, prompt.utf8.count > argumentLimit {
    throw AssistError.failed(String(localized: "The text is too long to hand to \(provider.product). Stage fewer files, or pick Claude or Other, which read it on their input.", bundle: .module))
  }
  // A command of the person's own reads the prompt on its input.
  let arguments = call?.arguments ?? words
  let input = call.map(\.input) ?? prompt

  let manager = FileManager.default
  let root = (NSTemporaryDirectory() as NSString).appendingPathComponent("gitatlas-assist-\(UUID().uuidString)")
  let work = (root as NSString).appendingPathComponent("work")
  let state = (root as NSString).appendingPathComponent("home")
  for folder in [work, state] { try manager.createDirectory(atPath: folder, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700]) }
  defer { try? manager.removeItem(atPath: root) }

  // Some of these tools are scripts that look their interpreter up on PATH, which is short for an app started from the Dock.
  let path = [(program as NSString).deletingLastPathComponent] + toolFolders() + (environment["PATH"] ?? "").split(separator: ":").map(String.init)
  var extra = ["NO_COLOR": "1", "PATH": path.joined(separator: ":")]
  // Copilot keeps a session history on disk: this run's goes with the folder.
  if provider == .copilot { extra["COPILOT_HOME"] = state }
  let merged = environment.merging(extra) { $1 }

  func run(_ arguments: [String]) async throws -> (code: Int32, out: String, err: String, timedOut: Bool) {
    let child = Child()
    child.process.executableURL = URL(fileURLWithPath: program)
    child.process.arguments = arguments
    child.process.currentDirectoryURL = URL(fileURLWithPath: work)
    child.process.environment = merged
    try Task.checkCancellation()
    do {
      let (code, out, err) = try await withTaskCancellationHandler {
        try await withCheckedThrowingContinuation { continuation in
          Execution(child, limit: replyLimit, grace: drainLimit) { continuation.resume(with: $0) }.start(stdin: input.map { Data($0.utf8) }, timeout: timeout)
        }
      } onCancel: { child.stop() }
      return (code, String(decoding: out, as: UTF8.self), err, child.timedOut)
    } catch {
      throw AssistError.failed(String(localized: "Could not start \(provider.product): \(error.localizedDescription)", bundle: .module))
    }
  }

  var (code, out, err, timedOut) = try await run(arguments)
  if provider == .copilot && code != 0 && err.contains("unknown option '\(telemetryFlag)'") {
    (code, out, err, timedOut) = try await run(arguments.filter { $0 != telemetryFlag })
  }
  try Task.checkCancellation()
  if timedOut { throw AssistError.timedOut(provider.subject) }
  if out.utf8.count > replyLimit { throw AssistError.failed(String(localized: "\(provider.product) printed more than can be read.", bundle: .module)) }
  if code != 0 {
    let said = err.split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }.joined(separator: " ")
    let advice = provider == .custom ? "" : String(localized: " If you are not signed in, \(provider.signIn).", bundle: .module)
    throw AssistError.failed(said.isEmpty ? String(localized: "\(provider.product) stopped with status \(code).\(advice)", bundle: .module) : said)
  }
  let reply = cleanCommitMessage(out)
  if reply.isEmpty { throw AssistError.empty(provider.subject) }
  return reply
}

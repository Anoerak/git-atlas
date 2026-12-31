import Foundation

// The assistants a person can pick. Every tool uses its own sign-in, so the app holds no key and no token for any of them.
// The same list, flags and words as the Linux app.
public enum AssistProvider: String, CaseIterable, Sendable {
  case claude, openai, gemini, copilot, custom

  // What an empty or an unknown saved value has always meant.
  public init(saved: String) { self = AssistProvider(rawValue: saved) ?? .copilot }

  public var label: String {
    switch self {
    case .claude: "Claude"
    case .openai: "OpenAI"
    case .gemini: "Gemini"
    case .copilot: "GitHub Copilot"
    case .custom: String(localized: "Other", bundle: .module)
    }
  }

  // The command line tool; none for a command of the person's own.
  public var tool: String? {
    switch self {
    case .claude: "claude"
    case .openai: "codex"
    case .gemini: "gemini"
    case .copilot: "copilot"
    case .custom: nil
    }
  }

  // The tool as a person knows it.
  public var product: String {
    switch self {
    case .claude: "Claude Code"
    case .openai: "OpenAI Codex"
    case .gemini: "Gemini CLI"
    case .copilot: "GitHub Copilot"
    case .custom: String(localized: "The command", bundle: .module)
    }
  }

  // Short, for a button or a sentence.
  public var noun: String {
    switch self {
    case .claude: "Claude"
    case .openai: "OpenAI"
    case .gemini: "Gemini"
    case .copilot: "Copilot"
    case .custom: String(localized: "your command", bundle: .module)
    }
  }

  // The same, to start a sentence.
  public var subject: String { self == .custom ? String(localized: "The command", bundle: .module) : noun }

  var signIn: String {
    switch self {
    case .claude: String(localized: "run `claude auth login` in a terminal", bundle: .module)
    case .openai: String(localized: "run `codex login` in a terminal", bundle: .module)
    case .gemini: String(localized: "run `gemini` once in a terminal and sign in", bundle: .module)
    case .copilot: String(localized: "run `copilot login` in a terminal", bundle: .module)
    case .custom: String(localized: "check the command in Settings", bundle: .module)
    }
  }

  // How far the tool lets the app keep it to text, said where it is chosen.
  public var limits: String {
    switch self {
    case .claude: String(localized: "Every tool of Claude Code is off, and it has no servers, skills or saved session.", bundle: .module)
    case .openai: String(localized: "Codex runs in its read-only sandbox, which stops it from writing but not from reading files, and keeps no session. It has no switch to turn its tools off.", bundle: .module)
    case .gemini: String(localized: "Gemini CLI has no switch to turn its tools off, and a run has no way to approve one. It may keep its own history of a run on this Mac. Use Other with your own command if that matters.", bundle: .module)
    case .copilot: String(localized: "Every tool of Copilot is off, and it has no servers or instructions of its own. Its state folder is deleted after each run.", bundle: .module)
    case .custom: String(localized: "It runs in an empty folder, with the text on its standard input, and its answer is read from its standard output. No file of a repository is in reach by a relative path.", bundle: .module)
    }
  }
}

public struct AssistConfig: Equatable, Sendable {
  public var provider: AssistProvider
  // The path of the tool; empty looks for it.
  public var toolPath: String
  public var model: String
  // The command of "Other": a program and its arguments.
  public var command: String

  public init(provider: AssistProvider = .copilot, toolPath: String = "", model: String = "", command: String = "") {
    self.provider = provider
    self.toolPath = toolPath
    self.model = model
    self.command = command
  }

  // Who gets the text, for the question before it is sent.
  public var recipient: String {
    switch provider {
    case .claude: String(localized: "a Claude model", bundle: .module)
    case .openai: String(localized: "an OpenAI model", bundle: .module)
    case .gemini: String(localized: "a Gemini model", bundle: .module)
    case .copilot: String(localized: "a GitHub Copilot model", bundle: .module)
    case .custom: String(localized: "the command you set (\(command.trimmingCharacters(in: .whitespaces)))", bundle: .module)
    }
  }
}

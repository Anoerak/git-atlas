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
    case .custom: "Other"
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
    case .custom: "The command"
    }
  }

  // Short, for a button or a sentence.
  public var noun: String {
    switch self {
    case .claude: "Claude"
    case .openai: "OpenAI"
    case .gemini: "Gemini"
    case .copilot: "Copilot"
    case .custom: "your command"
    }
  }

  // The same, to start a sentence.
  public var subject: String { self == .custom ? "The command" : noun }

  var signIn: String {
    switch self {
    case .claude: "run `claude auth login` in a terminal"
    case .openai: "run `codex login` in a terminal"
    case .gemini: "run `gemini` once in a terminal and sign in"
    case .copilot: "run `copilot login` in a terminal"
    case .custom: "check the command in Settings"
    }
  }

  // How far the tool lets the app keep it to text, said where it is chosen.
  public var limits: String {
    switch self {
    case .claude: "Every tool of Claude Code is off, and it has no servers, skills or saved session."
    case .openai: "Codex runs in its read-only sandbox, which stops it from writing but not from reading files, and keeps no session. It has no switch to turn its tools off."
    case .gemini: "Gemini CLI has no switch to turn its tools off, and a run has no way to approve one. It may keep its own history of a run on this Mac. Use Other with your own command if that matters."
    case .copilot: "Every tool of Copilot is off, and it has no servers or instructions of its own. Its state folder is deleted after each run."
    case .custom: "It runs in an empty folder, with the text on its standard input, and its answer is read from its standard output. No file of a repository is in reach by a relative path."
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
    case .claude: "a Claude model"
    case .openai: "an OpenAI model"
    case .gemini: "a Gemini model"
    case .copilot: "a GitHub Copilot model"
    case .custom: "the command you set (\(command.trimmingCharacters(in: .whitespaces)))"
    }
  }
}

import Foundation

// What the About window and a bug report say about the running build and the system. Nothing of the person, the computer,
// folders, repositories or tokens is in it. Ported from the Linux app.
public struct SystemFacts: Equatable, Sendable {
  public var version = ""
  public var build = ""
  // Only a build made from a checkout knows it.
  public var commit = ""
  public var compiler = ""
  public var configuration = ""
  public var target = ""
  public var system = ""
  public var language = ""

  public init() {}

  public struct Row: Equatable, Sendable {
    public var label: String
    public var value: String
  }

  // The same facts as the About window sets them out, a label and a value each. The target is left to `lines`.
  public var rows: [Row] {
    let spoken = Locale(identifier: "en").localizedString(forIdentifier: language) ?? language
    return [("Commit", clean(commit)), ("Built with", clean(compiler)), ("Build", clean(configuration).capitalized), ("System", clean(system)), ("Language", clean(spoken))]
      .filter { !$0.1.isEmpty }.map { Row(label: $0.0, value: $0.1) }
  }

  // A Markdown list, one fact a line. What is not known is left out.
  public var lines: String {
    let named = build.isEmpty ? clean(version) : "\(clean(version)) (build \(clean(build)))"
    let built = [commit.isEmpty ? "" : "commit \(clean(commit))", clean(compiler), clean(configuration), clean(target)].filter { !$0.isEmpty }.joined(separator: ", ")
    return [("Git Atlas", named), ("Build", built), ("System", clean(system)), ("Language", clean(language))]
      .filter { !$0.1.isEmpty }.map { "- \($0.0): \($0.1)" }.joined(separator: "\n")
  }

  // `info` is the app's Info.plist.
  public static func read(info: [String: Any], configuration: String, os: OperatingSystemVersion = ProcessInfo.processInfo.operatingSystemVersion, language: String = Locale.preferredLanguages.first ?? "") -> SystemFacts {
    func text(_ key: String) -> String { info[key] as? String ?? "" }
    #if arch(arm64)
    let arch = "arm64"
    #else
    let arch = "x86_64"
    #endif
    var facts = SystemFacts()
    facts.version = text("CFBundleShortVersionString")
    facts.build = text("CFBundleVersion")
    facts.commit = text("GitAtlasCommit")
    facts.compiler = xcodeName(text("DTXcode"), build: text("DTXcodeBuild"))
    facts.configuration = configuration
    facts.target = text("LSMinimumSystemVersion").isEmpty ? arch : "\(arch)-apple-macos\(text("LSMinimumSystemVersion"))"
    facts.system = "macOS \(os.majorVersion).\(os.minorVersion)\(os.patchVersion > 0 ? ".\(os.patchVersion)" : ""), \(arch)"
    facts.language = language
    return facts
  }

  // "2730" is Xcode 27.3, "2701" is 27.0.1.
  private static func xcodeName(_ number: String, build: String) -> String {
    guard number.count >= 3, let value = Int(number) else { return "" }
    let patch = value % 10 > 0 ? ".\(value % 10)" : ""
    return "Xcode \(value / 100).\(value / 10 % 10)\(patch)\(build.isEmpty ? "" : " (\(build))")"
  }

  // A value from outside stays on its own line and short.
  private func clean(_ text: String) -> String {
    let plain = String(String.UnicodeScalarView(text.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) && !CharacterSet.newlines.contains($0) }))
    return String(plain.trimmingCharacters(in: .whitespaces).prefix(120))
  }
}

public struct CreatedIssue: Equatable, Sendable {
  public var number: Int
  public var url: URL
}

public enum BugReport {
  public static let repository = "Anoerak/git-atlas"
  // GitHub refuses a longer address, and a browser should not be handed a whole log.
  static let maxAddress = 7_000
  private static let first = "## What happens\n\n"
  private static let newIssue = "https://github.com/\(repository)/issues/new?labels=bug"

  // The text the person starts from: a place for what happens, then the system.
  public static func skeleton(_ facts: SystemFacts) -> String { "\(first)\n\n## System\n\n\(facts.lines)\n" }

  // A report is worth sending when the person wrote something of their own.
  public static func isWritten(_ body: String, _ facts: SystemFacts) -> Bool {
    func words(_ text: String) -> [Substring] { text.split(whereSeparator: \.isWhitespace) }
    return !words(body).isEmpty && words(body) != words(skeleton(facts))
  }

  // The page that makes the same report in the browser, or nil when the text is too long for an address.
  public static func newIssuePage(title: String, body: String) -> URL? {
    let unreserved = CharacterSet(charactersIn: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._~")
    func escaped(_ text: String) -> String { text.trimmingCharacters(in: .whitespacesAndNewlines).addingPercentEncoding(withAllowedCharacters: unreserved) ?? "" }
    let address = "\(newIssue)&title=\(escaped(title))&body=\(escaped(body))"
    return address.utf8.count <= maxAddress ? URL(string: address) : nil
  }

  // The same page with nothing filled in, for a report that goes in by hand.
  public static var blankIssuePage: URL { URL(string: newIssue)! }

  // Makes the issue with the signed in account. The client is one for github.com.
  public static func create(_ client: GitHubClient, title: String, body: String) async throws -> CreatedIssue {
    let title = title.trimmingCharacters(in: .whitespacesAndNewlines)
    let answer = try await client.restCreate(client.resolve("/repos/\(repository)/issues"), body: .object(["title": .string(title), "body": .string(body), "labels": .array([.string("bug")])]))
    guard let number = answer["number"].int, number > 0, let url = answer["html_url"].string.flatMap(URL.init(string:)), url.scheme == "https" else {
      throw GitHubError.api(String(localized: "GitHub did not say which issue it made.", bundle: .module))
    }
    return CreatedIssue(number: number, url: url)
  }
}

import Foundation

public struct RemoteRef: Sendable, Equatable {
  public var host: String
  public var owner: String
  public var name: String
  public var slug: String { "\(owner)/\(name)" }
}

private let nameChars = "[A-Za-z0-9_.-]+"
// A dot is required so a drive path such as C:/repo never reads as a host.
private let hostChars = "[A-Za-z0-9-]+(?:\\.[A-Za-z0-9-]+)+"
// git@host:owner/name.git, host:owner/name
private let scpLike = try! NSRegularExpression(pattern: "^(?:[^@\\s/:]+@)?(\(hostChars)):(?!//)/?(\(nameChars))/(\(nameChars)?)(?:\\.git)?/?$")
// https://host/owner/name, ssh://git@host:22/owner/name, git://host/owner/name
private let urlLike = try! NSRegularExpression(pattern: "^(?:https?|ssh|git|git\\+ssh|ssh\\+git)://(?:[^@\\s/]+@)?(\(hostChars))(?::\\d+)?/(\(nameChars))/(\(nameChars)?)(?:\\.git)?/?$")
private let hostAliases = ["ssh.github.com": "github.com", "www.github.com": "github.com"]

public func parseRemoteURL(_ url: String) -> RemoteRef? {
  let text = url.trimmingCharacters(in: .whitespacesAndNewlines)
  let range = NSRange(text.startIndex..., in: text)
  guard let match = urlLike.firstMatch(in: text, range: range) ?? scpLike.firstMatch(in: text, range: range) else { return nil }
  func group(_ index: Int) -> String? { Range(match.range(at: index), in: text).map { String(text[$0]) } }
  guard let host = group(1), let owner = group(2), let name = group(3) else { return nil }
  let lower = host.lowercased()
  return RemoteRef(host: hostAliases[lower] ?? lower, owner: owner, name: name)
}

// `*` matches within one path segment, so `acme/*` never crosses the slash.
public func matchesRepoPattern(_ slug: String, _ pattern: String) -> Bool {
  let source = pattern.trimmingCharacters(in: .whitespaces).split(separator: "*", omittingEmptySubsequences: false)
    .map { NSRegularExpression.escapedPattern(for: String($0)) }.joined(separator: "[^/]*")
  return slug.range(of: "^\(source)$", options: [.regularExpression, .caseInsensitive]) != nil
}

public func isExcluded(_ slug: String, patterns: [String]) -> Bool { patterns.contains { matchesRepoPattern(slug, $0) } }

// The short repository name, or owner/name for the repositories whose short names collide.
public func repoLabels(_ repos: [String]) -> [String: String] {
  func short(_ repo: String) -> String { repo.split(separator: "/").last.map(String.init) ?? repo }
  let unique = Array(Set(repos))
  var count: [String: Int] = [:]
  for repo in unique { count[short(repo).lowercased(), default: 0] += 1 }
  return Dictionary(uniqueKeysWithValues: unique.map { ($0, (count[short($0).lowercased()] ?? 0) > 1 ? $0 : short($0)) })
}

// Every remote of a repository on the given host, as owner/name. Nothing is run when the repository has no such remote.
public func readRemoteSlugs(_ git: GitRunner, host: String) async -> [String] {
  guard let text = await git.probe(["config", "--get-regexp", "^remote\\..*\\.url$"]) else { return [] }
  var seen = Set<String>()
  return text.split(separator: "\n").compactMap { line -> String? in
    guard let url = line.split(separator: " ", maxSplits: 1).last, let ref = parseRemoteURL(String(url)), ref.host == host else { return nil }
    return seen.insert(ref.slug.lowercased()).inserted ? ref.slug : nil
  }
}

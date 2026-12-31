import Foundation

private let scpForm = try! NSRegularExpression(pattern: #"^(?:[^@/]+@)?([^:/]+):(?!//)(.+?)(?:\.git)?/?$"#)
private let schemeForm = try! NSRegularExpression(pattern: #"^(?:https?|ssh|git)://(?:[^@/]+@)?([^/:]+)(?::\d+)?/(.+?)(?:\.git)?/?$"#, options: .caseInsensitive)
private let anyScheme = try! NSRegularExpression(pattern: #"^[a-z][a-z0-9+.-]*://"#, options: .caseInsensitive)

private func groups(_ regex: NSRegularExpression, _ text: String) -> [String]? {
  let range = NSRange(text.startIndex..., in: text)
  guard let match = regex.firstMatch(in: text, range: range) else { return nil }
  return (1..<match.numberOfRanges).map { Range(match.range(at: $0), in: text).map { String(text[$0]) } ?? "" }
}

private func parseRemote(_ url: String) -> (host: String, path: String)? {
  if let scp = groups(scpForm, url), !scp[0].isEmpty, !scp[1].isEmpty, groups(anyScheme, url) == nil { return (scp[0], scp[1]) }
  if let web = groups(schemeForm, url), !web[0].isEmpty, !web[1].isEmpty { return (web[0], web[1]) }
  return nil
}

// Turns a git remote URL into the web URL of one commit, for GitHub-style hosts.
public func commitURL(remoteURL: String, hash: String) -> String? {
  guard let (host, path) = parseRemote(remoteURL.trimmingCharacters(in: .whitespacesAndNewlines)) else { return nil }
  let lower = host.lowercased()
  let segment = lower.contains("gitlab") ? "-/commit" : lower.contains("bitbucket") ? "commits" : "commit"
  return "https://\(host)/\(path)/\(segment)/\(hash)"
}

// The web page of a commit on origin, or on the first remote when there is no origin.
public func remoteCommitPage(_ git: GitRunner, hash: String) async throws -> URL {
  let remotes = await listRemotes(git)
  guard let name = remotes.contains("origin") ? "origin" : remotes.first else { throw ActionRefused(message: String(localized: "This repository has no remote.", bundle: .module)) }
  let url = await git.probe(["remote", "get-url", name])?.trimmingCharacters(in: .whitespacesAndNewlines)
  guard let url, let page = commitURL(remoteURL: url, hash: hash).flatMap(URL.init(string:)) else {
    throw ActionRefused(message: String(localized: "Cannot build a web address from the URL of remote \(name).", bundle: .module))
  }
  return page
}

public func commitMessage(_ git: GitRunner, hash: String) async throws -> String {
  try await git.run(["log", "-1", "--format=%B", hash, "--"]).trimmingCharacters(in: .whitespacesAndNewlines)
}

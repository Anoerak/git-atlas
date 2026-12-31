import Foundation

// What is settled before a pull request is opened from a branch, without asking anyone: the repository it goes to, the branch as
// the remote knows it, the bases to offer and what the title and the description start as.

// The places a template of the description may be, in the order GitHub looks.
private let templatePaths = [
  ".github/pull_request_template.md", ".github/PULL_REQUEST_TEMPLATE.md", "docs/pull_request_template.md", "pull_request_template.md",
]
// A template is read up to this many bytes; a longer one is not a template.
private let maxTemplate = 65_536

// The remote the pull request goes to: the one the branch tracks when it is on `host`, else origin, else the first that is.
public func targetRemote(_ remotes: [(name: String, url: String)], tracked: String?, host: String) -> (name: String, repo: RemoteRef)? {
  let host = host.trimmingCharacters(in: .whitespaces).lowercased()
  let onHost = remotes.compactMap { remote in
    parseRemoteURL(remote.url).flatMap { $0.host == host ? (name: remote.name, repo: $0) : nil }
  }
  return onHost.first { $0.name == tracked } ?? onHost.first { $0.name == "origin" } ?? onHost.first
}

// The branch as `remote` knows it: one that tracks origin/other goes up as "other"; one that tracks nothing, or a branch of
// another remote, goes up under its own name.
public func headOnRemote(_ branch: String, upstream: String?, remote: String) -> String {
  let prefix = "\(remote)/"
  guard let upstream, upstream.hasPrefix(prefix), upstream.count > prefix.count else { return branch }
  return String(upstream.dropFirst(prefix.count))
}

// The default branch first and the others by name. The branch itself and HEAD are not among them.
public func baseChoices(defaultBranch: String, remoteBranches: [String], head: String) -> [String] {
  let others = Set(remoteBranches).subtracting([head, "HEAD", defaultBranch, ""]).sorted()
  return (defaultBranch.isEmpty || defaultBranch == head ? [] : [defaultBranch]) + others
}

// The subject of the commit when the branch holds just one, else the last part of its name as words.
public func defaultPullTitle(branch: String, subject: String, commits: Int) -> String {
  let subject = subject.trimmingCharacters(in: .whitespacesAndNewlines)
  if commits == 1 && !subject.isEmpty { return subject }
  let last = branch.split(separator: "/", omittingEmptySubsequences: false).last.map(String.init) ?? branch
  let words = last.replacingOccurrences(of: "-", with: " ").replacingOccurrences(of: "_", with: " ").trimmingCharacters(in: .whitespaces)
  return words.prefix(1).uppercased() + words.dropFirst()
}

// The template of the repository when it has one, else the body of the commit when there is just one.
public func defaultPullBody(template: String?, commitBody: String, commits: Int) -> String {
  if let template, !template.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
    return template.replacingOccurrences(of: "\\s+\\z", with: "", options: .regularExpression) + "\n"
  }
  return commits == 1 ? commitBody.trimmingCharacters(in: .whitespacesAndNewlines) : ""
}

// Names typed as one text, with commas, spaces or lines between them, once each.
public func typedNames(_ text: String) -> [String] {
  var out: [String] = []
  for part in text.split(whereSeparator: { $0 == "," || $0.isWhitespace }) {
    let name = String(part.drop { $0 == "@" })
    if !name.isEmpty && !out.contains(name) { out.append(name) }
  }
  return out
}

// What is said when the pull request was made but some of what was asked after it was refused. One sentence that fits all is said once.
public func partialNote(_ refused: [(what: String, message: String)]) -> String? {
  guard let first = refused.first else { return nil }
  if refused.allSatisfy({ $0.message == first.message }) {
    let all = refused.map(\.what)
    let names = all.count == 1 ? all[0] : String(localized: "\(all.dropLast().joined(separator: ", ")) and \(all[all.count - 1])", bundle: .module)
    return String(localized: "The \(names) could not be set: \(first.message)", bundle: .module)
  }
  return refused.map { String(localized: "The \($0.what) could not be set: \($0.message)", bundle: .module) }.joined(separator: " ")
}

public struct PullStartFacts: Equatable, Sendable {
  public var remote: String
  // "owner/name" of the repository the remote names.
  public var repo: String
  // The branch as the remote knows it.
  public var head: String
  // Whether the remote has it already: a pull request needs that.
  public var pushed: Bool
  // Commits of the branch that the remote does not have yet: the pull request will not have them until they are pushed.
  public var unpushed: Int
  public var remoteBranches: [String]
  public var subject: String
  public var body: String
  public var template: String?
}

public struct PullStartRefused: Error, Equatable, Sendable {
  public var message: String
}

// The first template that is a plain file of the repository. A link, or a folder that leads out of it, is not followed, so that a
// repository cannot make the app send a file from elsewhere.
func readPullTemplate(root: String) -> String? {
  let base = URL(fileURLWithPath: root).resolvingSymlinksInPath().path
  for relative in templatePaths {
    let url = URL(fileURLWithPath: base).appendingPathComponent(relative)
    guard let found = try? FileManager.default.attributesOfItem(atPath: url.path),
          found[.type] as? FileAttributeType == .typeRegular, let size = found[.size] as? Int, size <= maxTemplate,
          url.resolvingSymlinksInPath().path.hasPrefix(base + "/"),
          let text = try? String(contentsOf: url, encoding: .utf8) else { continue }
    return text
  }
  return nil
}

// `branch` is a local branch of the repository at `root`; `host` is where the signed-in account lives.
public func readPullStartFacts(_ git: GitRunner, root: String, branch: String, host: String) async throws -> PullStartFacts {
  if branch.isEmpty || branch.hasPrefix("-") { throw PullStartRefused(message: String(localized: "That is not a branch.", bundle: .module)) }
  func probed(_ args: [String]) async -> String? {
    let text = await git.probe(args)?.trimmingCharacters(in: .whitespacesAndNewlines)
    return text?.isEmpty == false ? text : nil
  }
  let remotes = (await probed(["config", "--get-regexp", "^remote\\..*\\.url$"]) ?? "").split(separator: "\n").compactMap { line -> (name: String, url: String)? in
    let parts = line.split(separator: " ", maxSplits: 1)
    guard parts.count == 2, parts[0].hasPrefix("remote."), parts[0].hasSuffix(".url") else { return nil }
    return (String(parts[0].dropFirst("remote.".count).dropLast(".url".count)), String(parts[1]))
  }
  let tracked = await probed(["config", "--get", "branch.\(branch).remote"])
  guard let target = targetRemote(remotes, tracked: tracked, host: host) else { throw PullStartRefused(message: String(localized: "This repository has no remote on \(host).", bundle: .module)) }
  let upstream = await probed(["rev-parse", "--abbrev-ref", "--symbolic-full-name", "\(branch)@{upstream}"])
  let head = headOnRemote(branch, upstream: upstream, remote: target.name)
  let prefix = "refs/remotes/\(target.name)/"
  let remoteBranches = (await probed(["for-each-ref", "--format=%(refname)", prefix]) ?? "").split(separator: "\n").compactMap { line in
    line.hasPrefix(prefix) && line != "\(prefix)HEAD" ? String(line.dropFirst(prefix.count)) : nil
  }
  func last(_ format: String) async -> String { await probed(["log", "-1", "--format=\(format)", "--end-of-options", branch, "--"]) ?? "" }
  let pushed = remoteBranches.contains(head)
  let unpushed = pushed ? await probed(["rev-list", "--count", "\(prefix)\(head)..refs/heads/\(branch)", "--"]).flatMap { Int($0) } ?? 0 : 0
  return PullStartFacts(
    remote: target.name, repo: target.repo.slug, head: head, pushed: pushed, unpushed: unpushed, remoteBranches: remoteBranches,
    subject: await last("%s"), body: await last("%b"), template: readPullTemplate(root: root))
}

// How many commits `branch` has that remote/base lacks; 2 when that cannot be told, which is "more than one".
public func commitsAhead(_ git: GitRunner, remote: String, base: String, branch: String) async -> Int {
  let text = await git.probe(["rev-list", "--count", "\(remote)/\(base)..\(branch)", "--"])
  return text.flatMap { Int($0.trimmingCharacters(in: .whitespacesAndNewlines)) } ?? 2
}

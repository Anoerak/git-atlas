import Foundation

// What goes to the assistant for the text of a new pull request: the commits and changes of the branch against its base, the template of
// the repository, and the labels and milestones it offers. The reply is one JSON object, read back into a title, a description and
// the labels and milestone that are among those offered. The same rules as the Linux app.

private let maxCommits = 50
private let maxCommitText = 1_000
private let maxAllCommits = 8_000
private let maxTemplateText = 6_000
private let maxPullTitle = 256

public struct PullTextRequest: Sendable {
  public var remote: String
  public var base: String
  public var branch: String
  public var template: String?
  // Empty when the person cannot set labels or milestones.
  public var labels: [RepoChoices.Label]
  public var milestones: [String]

  public init(remote: String, base: String, branch: String, template: String?, labels: [RepoChoices.Label], milestones: [String]) {
    self.remote = remote
    self.base = base
    self.branch = branch
    self.template = template
    self.labels = labels
    self.milestones = milestones
  }
}

public struct PullTextJob: Equatable, Sendable {
  public var prompt: String
  public var consent: String
}

public struct PullText: Equatable, Sendable {
  public var title: String
  public var body: String
  // Only names the repository offers, spelled as it does.
  public var labels: [String]
  public var milestone: String?
}


private func cut(_ text: String, _ limit: Int) -> String {
  text.utf16.count <= limit ? text : "\(String(decoding: text.utf16.prefix(limit), as: UTF16.self))..."
}

private let pullRules = [
  "You write the title and the description of a pull request for the changes below.",
  "Reply with one JSON object and nothing else, in this form: {\"title\": string, \"body\": string, \"labels\": [string], \"milestone\": string or null}.",
  "The title is a summary in the imperative mood, at most 72 characters, without a final period.",
  "The body is Markdown. Say what changes for someone using or reviewing the project and why, not which files it touches.",
  "When a template is given, keep its headings and fill each one in; leave a section out only when it does not apply.",
  "Choose labels only from the list of labels, and only those that clearly apply; use an empty list when none does.",
  "Choose a milestone only from the list of milestones, or null.",
]

private struct BranchCommit {
  var subject: String
  var body: String
}

private func buildPrompt(_ request: PullTextRequest, commits: [BranchCommit], more: Int, files: [String], patches: FittedPatches) -> String {
  var lines = pullRules + ["", "Branch: \(request.branch) into \(request.base)"]
  if let template = request.template?.trimmingCharacters(in: .whitespacesAndNewlines), !template.isEmpty {
    lines += ["", "Template of the description:", cut(template, maxTemplateText)]
  }
  if !request.labels.isEmpty {
    lines += ["", "Labels:"] + request.labels.map { $0.description.isEmpty ? "- \($0.name)" : "- \($0.name): \($0.description)" }
  }
  if !request.milestones.isEmpty { lines += ["", "Milestones:"] + request.milestones.map { "- \($0)" } }
  lines += ["", "Commits (\(commits.count + more)):"]
  var used = 0
  for commit in commits {
    let text = commit.body.isEmpty
      ? "- \(commit.subject)"
      : "- \(commit.subject)\n  \(cut(commit.body, maxCommitText).replacingOccurrences(of: "\n", with: "\n  "))"
    used += text.utf16.count
    if used > maxAllCommits {
      lines.append("- ...")
      break
    }
    lines.append(text)
  }
  if more > 0 { lines.append("(\(more) older commits are not listed)") }
  lines += ["", "Files (\(files.count)):"] + files + ["", "Diff:", patches.text]
  if patches.omitted > 0 { lines.append("(\(patches.omitted) more \(patches.omitted == 1 ? "file is" : "files are") not shown)") }
  return lines.joined(separator: "\n")
}

private func consentText(_ request: PullTextRequest, commits: Int, shown: Int, chars: Int, leftOut: [LeftOutReason], to recipient: String) -> String {
  var lines = [
    String(localized: "Git Atlas sends these to \(recipient) to write the pull request:", bundle: .module),
    "- " + String(localized: "the changes of \(filesText(shown)) between \(request.base) and \(request.branch) (about \(max(1, Int((Double(chars) / 1024).rounded()))) KB)", bundle: .module),
    "- " + String(localized: "the messages of its \(commits) commits", bundle: .module),
  ]
  if !request.labels.isEmpty || !request.milestones.isEmpty { lines.append("- " + String(localized: "the names of the labels and milestones of the repository", bundle: .module)) }
  if request.template?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == false { lines.append("- " + String(localized: "the template of the description", bundle: .module)) }
  if !leftOut.isEmpty { lines += ["", String(localized: "\(filesText(leftOut.count)) left out: \(leftOutText(leftOut)).", bundle: .module)] }
  lines += ["", String(localized: "Nothing else leaves your computer.", bundle: .module)]
  return lines.joined(separator: "\n")
}

// Reads the commits and the changes of the branch against remote/base. A refusal says what to do.
public func preparePullText(_ git: GitRunner, request: PullTextRequest, config: AssistConfig = AssistConfig()) async throws -> PullTextJob {
  for name in [request.remote, request.base, request.branch] where !isValidRefName(name) { throw PullStartRefused(message: String(localized: "That is not a branch.", bundle: .module)) }
  let base = "\(request.remote)/\(request.base)"
  let log: String
  do {
    log = try await git.run(["log", "--reverse", "--max-count=\(maxCommits)", "--format=%s%x1f%b%x1e", "\(base)..\(request.branch)", "--"])
  } catch {
    throw PullStartRefused(message: String(localized: "\(base) is not known here. Fetch first.", bundle: .module))
  }
  let commits = log.components(separatedBy: "\u{1e}").compactMap { entry -> BranchCommit? in
    let fields = entry.trimmingCharacters(in: .newlines).components(separatedBy: "\u{1f}")
    guard fields.count >= 2, !fields[0].trimmingCharacters(in: .whitespaces).isEmpty else { return nil }
    return BranchCommit(subject: fields[0].trimmingCharacters(in: .whitespaces), body: fields[1].trimmingCharacters(in: .whitespacesAndNewlines))
  }
  if commits.isEmpty { throw PullStartRefused(message: String(localized: "\(request.branch) has no commit that \(base) lacks, so there is nothing to describe.", bundle: .module)) }
  let total = await git.probe(["rev-list", "--count", "\(base)..\(request.branch)", "--"]).flatMap { Int($0.trimmingCharacters(in: .whitespacesAndNewlines)) } ?? 0

  let range = "\(base)...\(request.branch)"
  let files = try await readDiffFiles(git, [range])
  var leftOut = files.compactMap { leftOutReason($0.path) }
  let included = files.filter { leftOutReason($0.path) == nil }
  var patches: [FilePatch] = []
  var held: [FilePatch] = []
  if !included.isEmpty {
    let paths = included.prefix(300).flatMap { file in file.oldPath.map { [$0, file.path] } ?? [file.path] }
    let all = splitPatch(try await git.run(["--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "-M", "-U2", range, "--"] + paths))
    // A key or token anywhere in a file's patch keeps that patch here, whatever the file is called.
    held = all.filter { patchHoldsSecret($0.patch) }
    patches = all.filter { !held.contains($0) }
    leftOut += held.map { _ in .secret }
  }
  let listed = files.map { file in
    let shown = leftOutReason(file.path) == nil && !held.contains { $0.header.hasSuffix("b/\(file.path)") }
    return "\(file.status.rawValue) \(file.path)" + (shown ? "" : " (changes not shown)")
  }
  if patches.isEmpty && !files.isEmpty {
    throw PullStartRefused(message: String(localized: "Git Atlas does not send \(leftOutText(leftOut)), and that is all this branch changes. Write the pull request yourself.", bundle: .module))
  }
  let fitted = fitPatches(patches)
  let more = max(0, total - commits.count)
  return PullTextJob(
    prompt: buildPrompt(request, commits: commits, more: more, files: listed, patches: fitted),
    consent: consentText(request, commits: commits.count + more, shown: fitted.shown, chars: fitted.text.utf16.count, leftOut: leftOut, to: config.recipient))
}

// Reads the reply: the object from the first { to the last }, since a reply may come wrapped in a fence or a sentence. Labels and a
// milestone the repository does not offer are dropped.
public func parsePullText(_ reply: String, labels: [String], milestones: [String], from provider: AssistProvider = .copilot) throws -> PullText {
  let unreadable = PullStartRefused(message: String(localized: "\(provider.subject) did not answer in the form asked for. Try again.", bundle: .module))
  guard let first = reply.firstIndex(of: "{"), let last = reply.lastIndex(of: "}"), first < last,
        let value = try? JSON(data: Data(reply[first...last].utf8)) else { throw unreadable }
  let title = String((value["title"].string ?? "").split(whereSeparator: \.isWhitespace).joined(separator: " ").prefix(maxPullTitle))
  if title.isEmpty { throw PullStartRefused(message: String(localized: "\(provider.subject) sent no title. Try again.", bundle: .module)) }
  func matching(_ wanted: String, _ offered: [String]) -> String? {
    let wanted = wanted.trimmingCharacters(in: .whitespaces).lowercased()
    return offered.first { $0.lowercased() == wanted }
  }
  var picked: [String] = []
  for name in value["labels"].array.compactMap(\.string) {
    if let found = matching(name, labels), !picked.contains(found) { picked.append(found) }
  }
  return PullText(
    title: title,
    body: (value["body"].string ?? "").replacingOccurrences(of: "\r\n", with: "\n").trimmingCharacters(in: .whitespacesAndNewlines),
    labels: picked,
    milestone: value["milestone"].string.flatMap { matching($0, milestones) })
}

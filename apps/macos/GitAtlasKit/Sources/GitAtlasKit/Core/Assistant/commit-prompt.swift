import Foundation

// A character budget stands in for tokens: about three characters of code make a token, so these leave the model room to answer.
public let patchBudget = 48_000
public let patchPerFile = 6_000
public let recentSubjectCount = 12

public struct FilePatch: Equatable, Sendable {
  // What follows "diff --git " on its first line, such as "a/src/x.ts b/src/x.ts".
  public var header: String
  public var patch: String

  public init(header: String, patch: String) {
    self.header = header
    self.patch = patch
  }
}

public struct FittedPatches: Equatable, Sendable {
  public var text: String
  public var shown: Int
  public var omitted: Int

  public init(text: String, shown: Int, omitted: Int) {
    self.text = text
    self.shown = shown
    self.omitted = omitted
  }
}

public struct PromptInput: Sendable {
  public var branch: String?
  public var recent: [String]
  // One line per staged file, such as "M src/x.ts"; a file that is left out is marked.
  public var files: [String]
  public var patches: FittedPatches
  // The message of the commit being amended; nil for a new commit.
  public var amending: String?

  public init(branch: String?, recent: [String], files: [String], patches: FittedPatches, amending: String?) {
    self.branch = branch
    self.recent = recent
    self.files = files
    self.patches = patches
    self.amending = amending
  }
}

// Lines are split on the "\n" scalar, not the character: a "\r\n" inside a diff is one Character in Swift.
private func firstLine(_ text: Substring) -> String {
  guard let end = text.unicodeScalars.firstIndex(of: "\n") else { return String(text) }
  return String(text.unicodeScalars[..<end])
}

private func trimTrailingNewlines(_ text: String) -> String {
  let scalars = text.unicodeScalars
  var end = scalars.endIndex
  while end > scalars.startIndex, scalars[scalars.index(before: end)] == "\n" { end = scalars.index(before: end) }
  return String(scalars[..<end])
}

// The output of `git diff` as one entry per file.
public func splitPatch(_ output: String) -> [FilePatch] {
  let marker = try! Regex(#"(?m)^diff --git "#)
  var parts: [Substring] = []
  var cursor = output.startIndex
  for range in output.ranges(of: marker) {
    parts.append(output[cursor..<range.lowerBound])
    cursor = range.upperBound
  }
  parts.append(output[cursor...])
  return parts
    .filter { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
    .map { FilePatch(header: firstLine($0), patch: trimTrailingNewlines("diff --git " + $0)) }
}

// Lengths are UTF-16 units, as in the extension. A cut that lands inside a surrogate pair becomes U+FFFD here.
public func fitPatches(_ patches: [FilePatch], budget: Int = patchBudget, perFile: Int = patchPerFile) -> FittedPatches {
  var parts: [String] = []
  var used = 0
  for filePatch in patches {
    let patch = filePatch.patch
    let length = patch.utf16.count
    let cut = length > perFile
      ? "\(String(decoding: patch.utf16.prefix(perFile), as: UTF16.self))\n... (\(length - perFile) more characters of this file are not shown)"
      : patch
    let cutLength = cut.utf16.count
    if !parts.isEmpty && used + cutLength > budget { break }
    parts.append(cut)
    used += cutLength
  }
  return FittedPatches(text: parts.joined(separator: "\n"), shown: parts.count, omitted: patches.count - parts.count)
}

private let rules = [
  "You write the commit message for the changes below.",
  "Reply with the commit message only: no quotes, no code fences and no explanation.",
  "The first line is a summary in the imperative mood, at most 72 characters, without a final period.",
  "Add a body, wrapped at 72 characters and separated by a blank line, only when the change needs its reason explained.",
  "Say what the change does for someone reading the history, not which files it touches.",
  "When the recent commits follow a convention, such as Conventional Commits, follow it too.",
]

public func buildCommitPrompt(_ input: PromptInput) -> String {
  var lines = rules + [""]
  if let amending = input.amending {
    lines += ["These changes are the commit being amended plus anything newly staged. Its current message is:", amending, ""]
  }
  if let branch = input.branch, !branch.isEmpty { lines.append("Branch: \(branch)") }
  if !input.recent.isEmpty { lines += ["Recent commit subjects:"] + input.recent.map { "- \($0)" } }
  lines += ["", "Files (\(input.files.count)):"] + input.files + ["", "Diff:", input.patches.text]
  let omitted = input.patches.omitted
  if omitted > 0 { lines.append("(\(omitted) more \(omitted == 1 ? "file is" : "files are") not shown)") }
  return lines.joined(separator: "\n")
}

nonisolated(unsafe) private let fence = try! Regex(#"```[\w-]*\n([\s\S]*?)\n?```"#)
nonisolated(unsafe) private let label = try! Regex(#"(commit message|message)\s*:\s*"#).ignoresCase()
nonisolated(unsafe) private let trailingSpace = try! Regex(#"\s+\z"#)

// Models sometimes wrap the message in a fence or quotes, or label it; the commit gets the message alone.
public func cleanCommitMessage(_ reply: String) -> String {
  var text = reply.replacingOccurrences(of: "\r\n", with: "\n").trimmingCharacters(in: .whitespacesAndNewlines)
  if let match = text.wholeMatch(of: fence), let inner = match.output[1].substring {
    text = inner.trimmingCharacters(in: .whitespacesAndNewlines)
  }
  if let match = text.prefixMatch(of: label) { text = String(text[match.range.upperBound...]) }
  if !text.contains("\n"), text.utf16.count >= 2, let first = text.first, "\"'`".contains(first), text.last == first {
    text = String(text.dropFirst().dropLast())
  }
  let lines = text.split(separator: "\n", omittingEmptySubsequences: false).map { String($0).replacing(trailingSpace, with: "") }
  return lines.joined(separator: "\n")
    .replacingOccurrences(of: "\n{3,}", with: "\n\n", options: .regularExpression)
    .trimmingCharacters(in: .whitespacesAndNewlines)
}

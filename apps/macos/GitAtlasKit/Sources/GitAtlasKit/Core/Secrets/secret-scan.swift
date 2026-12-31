import Foundation

// Looking for secrets in what is about to be committed, and in the history. Everything is read from the repository on this
// machine and nothing is sent anywhere.

private let plainDiff = ["-U0", "--no-renames", "--no-color", "--no-ext-diff", "--no-textconv", "--submodule=short", "--src-prefix=a/", "--dst-prefix=b/"]
// A partial clone would otherwise fetch what it left out, from the remote.
private let offline = ["GIT_NO_LAZY_FETCH": "1"]

// A name as git quotes it when it holds a quote, a backslash, a control character or a byte outside ASCII.
func unquotedPath(_ path: String) -> String {
  guard path.count > 1, path.hasPrefix("\""), path.hasSuffix("\"") else { return path }
  var bytes: [UInt8] = []
  var rest = Array(path.utf8.dropFirst().dropLast())[...]
  while let byte = rest.popFirst() {
    guard byte == UInt8(ascii: "\\"), let next = rest.popFirst() else {
      bytes.append(byte)
      continue
    }
    if (48...55).contains(next), rest.count >= 2 {
      let digits = [next, rest.removeFirst(), rest.removeFirst()]
      bytes.append(digits.reduce(0) { $0 &* 8 &+ ($1 &- 48) })
    } else {
      bytes.append(next == UInt8(ascii: "t") ? 9 : next == UInt8(ascii: "n") ? 10 : next)
    }
  }
  return String(decoding: bytes, as: UTF8.self)
}

// Takes the output of git diff or git log -p line by line.
struct SecretScanner {
  private(set) var found: [SecretFinding] = []
  private(set) var commits = 0
  private var index: [String: Int] = [:]
  private var commit: String?
  private var subject: String?
  private var path = ""
  private var inHunk = false
  // The marker columns of a hunk line: one, or one for each parent of a merge.
  private var columns = 1
  private var line = 0
  // The line of a key's header whose body has not come yet.
  private var openKey: Int?

  mutating func read(_ bytes: [UInt8]) {
    if inHunk, let first = bytes.first, first == UInt8(ascii: "+") || first == UInt8(ascii: " ") || first == UInt8(ascii: "-") || first == UInt8(ascii: "\\") {
      hunkLine(bytes)
      return
    }
    inHunk = false
    if bytes.first == 1 {
      let fields = String(decoding: bytes.dropFirst(), as: UTF8.self).split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
      commit = fields.first.map(String.init)
      subject = fields.count > 1 ? String(fields[1]) : ""
      commits += 1
      path = ""
    } else if bytes.starts(with: "@@".utf8) {
      startHunk(bytes)
    } else if bytes.starts(with: "diff ".utf8) {
      path = diffPath(String(decoding: bytes, as: UTF8.self))
    } else if bytes.starts(with: "new file mode".utf8) || (bytes.starts(with: "+++ ".utf8) && !bytes.starts(with: "+++ /dev/null".utf8)) {
      named()
    } else if bytes.starts(with: "Binary files ".utf8), !String(decoding: bytes, as: UTF8.self).hasSuffix(" and /dev/null differ") {
      named()
    }
  }

  // "diff --git a/x b/x" names the file twice, as renames are off; a merge's "diff --cc x" once.
  private func diffPath(_ header: String) -> String {
    if header.hasPrefix("diff --git ") {
      let both = header.dropFirst("diff --git ".count).utf8
      let one = String(decoding: both.prefix((both.count - 1) / 2), as: UTF8.self)
      return String(unquotedPath(one).dropFirst(2))
    }
    return unquotedPath(header.split(separator: " ", maxSplits: 2).dropFirst(2).joined(separator: " "))
  }

  private mutating func startHunk(_ bytes: [UInt8]) {
    columns = max(1, bytes.prefix { $0 == UInt8(ascii: "@") }.count - 1)
    let header = String(decoding: bytes, as: UTF8.self)
    line = header.firstMatch(of: /\+(\d+)/).flatMap { Int($0.1) } ?? 0
    openKey = nil
    inHunk = true
  }

  private mutating func hunkLine(_ bytes: [UInt8]) {
    if bytes.first == UInt8(ascii: "\\") { return }
    let marks = bytes.prefix(columns)
    // A removed line is not in the file as it is committed.
    if marks.contains(UInt8(ascii: "-")) { return }
    defer { line += 1 }
    // In a merge, a line one parent already has was found there.
    guard marks.allSatisfy({ $0 == UInt8(ascii: "+") }) else {
      openKey = nil
      return
    }
    let content = bytes.dropFirst(columns)
    if let header = openKey {
      if let mark = keyBodyMark(content) {
        add(.privateKey, line: header, mark: mark)
        openKey = nil
      } else if !isKeyHeaderField(content) {
        openKey = nil
      }
    }
    for secret in lineSecrets(content) { add(secret.kind, line: line, mark: secret.mark) }
    if endsWithKeyHeader(content) { openKey = line }
  }

  private mutating func named() {
    if !path.isEmpty, let kind = secretFileKind(path) { add(kind, line: nil, mark: "") }
  }

  private mutating func add(_ kind: SecretKind, line: Int?, mark: String) {
    let finding = SecretFinding(kind: kind, path: path, line: line, commit: commit, subject: subject, mark: mark)
    if let at = index[finding.id] {
      // The log runs from the newest commit back, so the last one seen is the one that brought it in.
      if commit != nil { found[at] = finding }
    } else {
      index[finding.id] = found.count
      found.append(finding)
    }
  }
}

// Filled from the one thread that reads git's output, and read once that has ended.
private final class ScanBox: @unchecked Sendable {
  var scanner = SecretScanner()
}

// What goes into the next commit: the index against HEAD, or against HEAD's parent when the last commit is being amended.
public func scanStagedSecrets(_ git: GitRunner, amend: Bool) async throws -> [SecretFinding] {
  let box = ScanBox()
  try await git.eachLine(["diff"] + plainDiff + (try await diffBase(git, amend: amend)) + ["--"], env: offline) { box.scanner.read($0) }
  return box.scanner.found
}

// Every commit that a branch, a tag or a stash reaches. `progress` is told how many of how many commits are read.
public func scanHistorySecrets(_ git: GitRunner, progress: @escaping @Sendable (_ read: Int, _ total: Int) -> Void) async throws -> [SecretFinding] {
  let count = try await git.run(["rev-list", "--all", "--count"])
  let total = Int(count.trimmingCharacters(in: .whitespacesAndNewlines)) ?? 0
  progress(0, total)
  let box = ScanBox()
  let log = ["log", "--all", "--root", "--cc", "-p", "--no-show-signature", "--format=%x01%H%x09%s"] + plainDiff + ["--"]
  try await git.eachLine(log, env: offline) { line in
    box.scanner.read(line)
    if line.first == 1, box.scanner.commits % 50 == 0 { progress(box.scanner.commits, total) }
  }
  progress(box.scanner.commits, total)
  return box.scanner.found
}

// A line of .gitignore that matches this one file.
func ignorePattern(_ path: String) -> String {
  var escaped = ""
  for character in path {
    if "\\*?[".contains(character) { escaped.append("\\") }
    escaped.append(character)
  }
  // Git drops trailing spaces unless each one is escaped.
  let spaces = escaped.reversed().prefix { $0 == " " }.count
  return "/" + escaped.dropLast(spaces) + String(repeating: "\\ ", count: spaces)
}

// Takes a file that was about to be added out of the index and names it in the .gitignore at the root.
public func ignoreNewFile(_ git: GitRunner, path: String) async throws {
  let file = URL(fileURLWithPath: git.cwd).appendingPathComponent(".gitignore")
  // Writing through a link would change a file somewhere else.
  if (try? FileManager.default.destinationOfSymbolicLink(atPath: file.path)) != nil {
    throw ActionRefused(message: String(localized: ".gitignore is a link, so it is left as it is.", bundle: .module))
  }
  var text = FileManager.default.fileExists(atPath: file.path) ? try Data(contentsOf: file) : Data()
  _ = try await git.run(["--literal-pathspecs", "reset", "-q", "--", path])
  if let last = text.last, last != 10 { text.append(10) }
  text.append(contentsOf: (ignorePattern(path) + "\n").utf8)
  try text.write(to: file)
}

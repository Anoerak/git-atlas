import Foundation
import Testing
@testable import GitAtlasKit

// Put together here, so that this file holds nothing that looks like a token.
private let letters = "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8s9T0u1V2w3X4y5Z6"
private func made(_ prefix: String, _ length: Int) -> String { prefix + String((letters + letters + letters).prefix(length)) }
private let token = made("gh" + "p_", 36)
private let header = "-----BEGIN " + "OPENSSH PRIVATE KEY-----"
private let privateKey = header + "\n" + made("b3Blbn", 64) + "\n-----END " + "OPENSSH PRIVATE KEY-----\n"

private func kinds(_ line: String) -> [SecretKind] { lineSecrets(ArraySlice(line.utf8)).map(\.kind) }

private func summary(_ findings: [SecretFinding]) -> [String] {
  findings.map { "\($0.path) \($0.kind.rawValue)\($0.line.map { " \($0)" } ?? "")" }.sorted()
}

struct SecretRuleTests {
  @Test func filesAreToldByTheirNames() {
    let expected: [String: SecretKind?] = [
      ".env": .environmentFile, "api/.env.production": .environmentFile, ".env.example": nil, ".env.local.sample": nil,
      "id_rsa": .keyFile, "keys/id_ed25519": .keyFile, "id_rsa.pub": nil, "upload.jks": .keyFile, "cert.p12": .keyFile,
      "certificate.pem": nil, "Talk.key": nil, ".netrc": .credentialsFile, "secrets.yml": .credentialsFile,
      "config/credentials.json": .credentialsFile, "credentials": .credentialsFile, "secrets.swift": nil, "secrets.test.ts": nil,
      "terraform.tfstate": .credentialsFile, ".npmrc": nil, "src/environment.ts": nil,
    ]
    for (path, kind) in expected { #expect(secretFileKind(path) == kind, "\(path)") }
  }

  @Test func knownFormatsAreFoundInALine() {
    let lines: [(String, SecretKind)] = [
      ("token = \"\(token)\"", .githubToken),
      (made("github_" + "pat_", 82), .githubToken),
      ("key: " + made("AK" + "IA", 16).uppercased(), .awsKey),
      (made("gl" + "pat-", 20), .gitlabToken),
      ("xo" + "xb-123456789012-" + made("", 24), .slackToken),
      ("https://hooks.slack" + ".com/services/T01234567/B01234567/" + made("", 24), .slackWebhook),
      (made("sk" + "_live_", 24), .stripeKey),
      (made("AI" + "za", 35), .googleKey),
      (made("s" + "k-proj-", 48), .apiKey),
      (made("np" + "m_", 36), .npmToken),
      ("//registry.npmjs.org/:_auth" + "Token=" + made("", 36), .npmToken),
      ("S" + "G." + made("", 22) + "." + made("", 43), .sendgridKey),
      ("AccountKey=" + made("", 86) + "==", .azureKey),
      ("\"private_key\": \"\(header)\\n\(made("b3Blbn", 64))\\n\"", .privateKey),
    ]
    for (line, kind) in lines { #expect(kinds(line) == [kind], "\(kind)") }
  }

  @Test func ordinaryTextAndPlaceholdersAreNot() {
    for line in [
      "let password = readPassword()", "class=\"sk-button sk-button--primary\"", "gh" + "p_" + String(repeating: "x", count: 36),
      "AK" + "IAIOSFODNN7EXAMPLE", "//registry.npmjs.org/:_authToken=${NPM_TOKEN}", header, "risk-assessment-for-the-next-quarter-of-the-project-team",
    ] { #expect(kinds(line) == [], "\(line)") }
  }

  @Test func whatIsRememberedHoldsNoPartOfTheValue() {
    var scanner = SecretScanner()
    for line in ["diff --git a/c.js b/c.js", "+++ b/c.js", "@@ -0,0 +1 @@", "+const t = '\(token)'"] { scanner.read(Array(line.utf8)) }
    let finding = scanner.found[0]
    #expect(finding.id.count < 60 && !finding.id.contains(token.suffix(36).prefix(6)))
    #expect(summary(scanner.found) == ["c.js githubToken 1"])
  }

  @Test func aQuotedNameIsReadBack() {
    #expect(unquotedPath(#""a/caf\303\251 \"x\".env""#) == "a/café \"x\".env")
    #expect(unquotedPath("a/plain") == "a/plain")
  }

  @Test func outputIsSplitIntoLinesAcrossChunks() {
    var lines: [String] = []
    var splitter = LineSplitter(longest: 6)
    for chunk in ["one\ntw", "o\n\nabcdefgh", "ij\nlast"] { splitter.take(Data(chunk.utf8)) { lines.append(String(decoding: $0, as: UTF8.self)) } }
    splitter.finish { lines.append(String(decoding: $0, as: UTF8.self)) }
    #expect(lines == ["one", "two", "", "abcdef", "last"])
  }
}

struct SecretScanTests {
  @Test func whatIsStagedIsLookedThrough() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "config.js", text: "one\nconst old = '\(made("gl" + "pat-", 20))'\n")
    try await repo.commit("more", file: ".env.old", text: "A=1\n")
    // The token that was there already is removed, not added; the deleted file is not part of what is committed.
    try repo.write("config.js", "one\ntwo\nconst t = '\(token)'\n")
    try repo.write(".env", "PASSWORD=hunter2\n")
    try repo.write("deploy/id_rsa", privateKey)
    try repo.write("café notes.txt", privateKey)
    try repo.write("unstaged.txt", token + "\n")
    try await repo.sh("rm", "-q", ".env.old")
    try await repo.sh("add", "config.js", ".env", "deploy/id_rsa", "café notes.txt")
    let found = try await scanStagedSecrets(repo.git, amend: false)
    #expect(summary(found) == [".env environmentFile", "café notes.txt privateKey 1", "config.js githubToken 3", "deploy/id_rsa keyFile", "deploy/id_rsa privateKey 1"])
    #expect(found.allSatisfy { $0.commit == nil })
  }

  @Test func anAmendLooksThroughTheLastCommitToo() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try await repo.commit("token", file: "t.txt", text: token + "\n")
    #expect(try await scanStagedSecrets(repo.git, amend: false).isEmpty)
    #expect(summary(try await scanStagedSecrets(repo.git, amend: true)) == ["t.txt githubToken 1"])
  }

  @Test func theHistoryNamesTheCommitThatBroughtItIn() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("start", file: "k.p12", text: "\u{0}\u{1}binary")
    try await repo.commit("add token", file: "t.txt", text: "\(token)\n")
    try await repo.commit("touch it", file: "t.txt", text: "\(token)\nmore\n")
    try await repo.commit("take it out", file: "t.txt", text: "more\n")
    // A token that only the resolution of a merge holds.
    try await repo.sh("switch", "-q", "-c", "side")
    try await repo.commit("side", file: "m.txt", text: "side\n")
    try await repo.sh("switch", "-q", "main")
    try await repo.commit("main", file: "m.txt", text: "main\n")
    await repo.attempt("merge", "-q", "side")
    try repo.write("m.txt", "both\n\(made("gl" + "pat-", 20))\n")
    try await repo.sh("add", "m.txt")
    try await repo.sh("commit", "-q", "-m", "merge side")
    let seen = Progress()
    let found = try await scanHistorySecrets(repo.git) { seen.add($0, of: $1) }
    #expect(summary(found) == ["k.p12 keyFile", "m.txt gitlabToken 2", "t.txt githubToken 1"])
    #expect(Dictionary(uniqueKeysWithValues: found.map { ($0.path, $0.subject ?? "") }) == ["k.p12": "start", "t.txt": "add token", "m.txt": "merge side"])
    #expect(seen.last?.0 == 7 && seen.last?.1 == 7)
  }

  @Test func aCancelledSearchStops() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("start")
    let task = Task {
      try? await Task.sleep(for: .seconds(5))
      return try await scanHistorySecrets(repo.git) { _, _ in }
    }
    task.cancel()
    await #expect(throws: CancellationError.self) { try await task.value }
  }

  @Test func cancellingWhileGitWritesStopsIt() async throws {
    let repo = try await FixtureRepo()
    // More than a pipe holds, so git is still writing when the first line arrives.
    try await repo.commit("start", file: "long.txt", text: String(repeating: "a line of text\n", count: 200_000))
    let running = Running()
    let task = Task {
      try await Task.sleep(for: .milliseconds(200))
      try await repo.git.eachLine(["log", "-p"]) { _ in running.cancel() }
    }
    running.hold(task)
    await #expect(throws: CancellationError.self) { try await task.value }
    #expect(running.lines > 0 && running.lines < 200_000)
  }

  @Test func aNewFileCanBeIgnoredInstead() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: ".gitignore", text: "build")
    try repo.write("keys/[1] *.env ", "A=1\n")
    try repo.write("keys/1 x.env ", "A=1\n")
    try await repo.sh("add", "-A")
    try await ignoreNewFile(repo.git, path: "keys/[1] *.env ")
    let status = try await readStatus(repo.git)
    #expect(status.staged.map(\.path) == ["keys/1 x.env "])
    #expect(status.untracked.isEmpty)
    #expect(status.changed.map(\.path) == [".gitignore"])
  }

  @Test func ignoringBeforeTheFirstCommitWorks() async throws {
    let repo = try await FixtureRepo()
    try repo.write(".env", "A=1\n")
    try await repo.sh("add", ".env")
    try await ignoreNewFile(repo.git, path: ".env")
    let status = try await readStatus(repo.git)
    #expect(status.staged.isEmpty)
    #expect(status.untracked.map(\.path) == [".gitignore"])
  }

  @Test func aLinkedIgnoreFileIsLeftAlone() async throws {
    let repo = try await FixtureRepo()
    let outside = repo.root + "/elsewhere"
    try "mine\n".write(toFile: outside, atomically: true, encoding: .utf8)
    try FileManager.default.createSymbolicLink(atPath: repo.path + "/.gitignore", withDestinationPath: outside)
    try repo.write(".env", "A=1\n")
    try await repo.sh("add", ".env")
    await #expect(throws: ActionRefused.self) { try await ignoreNewFile(repo.git, path: ".env") }
    #expect(try String(contentsOfFile: outside, encoding: .utf8) == "mine\n")
    #expect(try await readStatus(repo.git).staged.map(\.path) == [".env"])
  }

  @Test func theAssistantIsNotSentAFileThatHoldsOne() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "config.js", text: "const t = '\(token)'\n")
    try repo.write("config.js", "const t = process.env.TOKEN\n")
    try repo.write("readme.md", "hello\n")
    try await repo.sh("add", "-A")
    // The token is only on the removed line, which the patch would carry to the assistant.
    let changes = try await readStagedChanges(repo.git, amend: false)
    #expect(changes.included.map(\.path) == ["readme.md"])
    #expect(changes.leftOut.map(\.file.path) == ["config.js"] && changes.leftOut.map(\.reason) == [.secret])
    #expect(!changes.patches.map(\.patch).joined().contains(token))
  }
}

private final class Running: @unchecked Sendable {
  private let lock = NSLock()
  private var task: Task<Void, Error>?
  private var seen = 0
  func hold(_ task: Task<Void, Error>) { lock.withLock { self.task = task } }
  func cancel() {
    lock.withLock {
      seen += 1
      task?.cancel()
    }
  }
  var lines: Int { lock.withLock { seen } }
}

private final class Progress: @unchecked Sendable {
  private let lock = NSLock()
  private var seen: [(Int, Int)] = []
  func add(_ read: Int, of total: Int) { lock.withLock { seen.append((read, total)) } }
  var last: (Int, Int)? { lock.withLock { seen.last } }
}

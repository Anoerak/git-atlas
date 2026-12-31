import CryptoKit
import Foundation

// What a repository should not hold. A file's name gives some away, the format of a line the others. Nothing is guessed from how
// random a text looks, to keep false alarms low.
public enum SecretKind: String, Sendable, CaseIterable {
  case environmentFile, keyFile, credentialsFile
  case privateKey, awsKey, githubToken, gitlabToken, slackToken, slackWebhook, stripeKey, googleKey, apiKey, npmToken, sendgridKey, azureKey

  public var title: String {
    switch self {
    case .environmentFile: String(localized: "Environment file", bundle: .module)
    case .keyFile: String(localized: "Key file", bundle: .module)
    case .credentialsFile: String(localized: "Credentials file", bundle: .module)
    case .privateKey: String(localized: "Private key", bundle: .module)
    case .awsKey: String(localized: "AWS access key", bundle: .module)
    case .githubToken: String(localized: "GitHub token", bundle: .module)
    case .gitlabToken: String(localized: "GitLab token", bundle: .module)
    case .slackToken: String(localized: "Slack token", bundle: .module)
    case .slackWebhook: String(localized: "Slack webhook address", bundle: .module)
    case .stripeKey: String(localized: "Stripe live key", bundle: .module)
    case .googleKey: String(localized: "Google API key", bundle: .module)
    case .apiKey: String(localized: "Secret API key (sk-)", bundle: .module)
    case .npmToken: String(localized: "npm token", bundle: .module)
    case .sendgridKey: String(localized: "SendGrid key", bundle: .module)
    case .azureKey: String(localized: "Azure storage key", bundle: .module)
    }
  }
}

public struct SecretFinding: Sendable, Equatable, Identifiable {
  public var kind: SecretKind
  public var path: String
  // The line in the file as it is committed; nil when the file's name is the finding.
  public var line: Int?
  // In the history: the oldest commit that has it, and that commit's subject.
  public var commit: String?
  public var subject: String?
  // Tells one value from another without keeping it: the start of its SHA-256. Empty for a finding by name.
  var mark = ""

  // What a dismissal remembers. It holds no part of the value.
  public var id: String { "\(kind.rawValue):\(mark):\(path)" }
}

// The findings of one file, for a list that shows each file once.
public struct SecretFile: Sendable, Equatable, Identifiable {
  public var path: String
  public var findings: [SecretFinding]
  public var id: String { path }
}

public func secretsByFile(_ findings: [SecretFinding]) -> [SecretFile] {
  var files: [SecretFile] = []
  for finding in findings {
    if let at = files.firstIndex(where: { $0.path == finding.path }) {
      files[at].findings.append(finding)
    } else {
      files.append(SecretFile(path: finding.path, findings: [finding]))
    }
  }
  return files
}

public func secretFileKind(_ path: String) -> SecretKind? {
  let name = (path.split(separator: "/").last.map(String.init) ?? path).lowercased()
  let parts = name.split(separator: ".", omittingEmptySubsequences: false).map(String.init)
  let ending = parts.count > 1 ? parts[parts.count - 1] : ""
  if name == ".env" || name.hasPrefix(".env.") { return ["example", "sample", "template", "dist"].contains(ending) ? nil : .environmentFile }
  if ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].contains(name) || ["p12", "pfx", "jks", "keystore", "ppk"].contains(ending) { return .keyFile }
  if [".netrc", ".pypirc", ".htpasswd"].contains(name) || name.hasSuffix(".tfstate") || name.hasSuffix(".tfstate.backup") { return .credentialsFile }
  // credentials.json or secrets.yml, not secrets.swift.
  if ["credentials", "secret", "secrets"].contains(parts[0]),
     parts.count == 1 || (parts.count == 2 && ["json", "yml", "yaml", "toml", "ini", "env", "properties", "txt"].contains(ending)) {
    return .credentialsFile
  }
  return nil
}

private struct Rule: @unchecked Sendable {
  let kind: SecretKind
  // Literal texts, one of which a line must hold before the pattern is tried: patterns alone are slow over a long history.
  let needles: [[UInt8]]
  let pattern: NSRegularExpression

  init(_ kind: SecretKind, _ needles: [String], _ pattern: String) {
    self.kind = kind
    self.needles = needles.map { Array($0.utf8) }
    self.pattern = try! NSRegularExpression(pattern: pattern)
  }
}

private let keyHeader = #"-----BEGIN [A-Z0-9 ]*PRIVATE KEY(?: BLOCK)?-----"#

private let rules: [Rule] = [
  // A key written on one line, as in a JSON file. One on lines of its own is found by its header and the line under it.
  Rule(.privateKey, ["PRIVATE KEY"], keyHeader + #"(?:\\[rn]|\s)+[A-Za-z0-9+/=]{32,}"#),
  Rule(.awsKey, ["AKIA", "ASIA"], #"(?<![A-Z0-9])(?:AKIA|ASIA)[A-Z0-9]{16}(?![A-Z0-9])"#),
  Rule(.githubToken, ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"], #"(?<![A-Za-z0-9_])(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,})"#),
  Rule(.gitlabToken, ["glpat-"], #"(?<![A-Za-z0-9_-])glpat-[A-Za-z0-9_-]{20,}"#),
  Rule(.slackToken, ["xox"], #"(?<![A-Za-z0-9-])xox[abprs]-[0-9]{8,}-[A-Za-z0-9-]{8,}"#),
  Rule(.slackWebhook, ["hooks.slack.com"], #"hooks\.slack\.com/services/T[A-Z0-9]{6,}/B[A-Z0-9]{6,}/[A-Za-z0-9]{20,}"#),
  Rule(.stripeKey, ["_live_"], #"(?<![A-Za-z0-9_])(?:sk|rk)_live_[A-Za-z0-9]{20,}"#),
  Rule(.googleKey, ["AIza"], #"(?<![A-Za-z0-9_-])AIza[0-9A-Za-z_-]{35}(?![0-9A-Za-z_-])"#),
  Rule(.apiKey, ["sk-"], #"(?<![A-Za-z0-9_-])sk-(?:(?:ant|proj|svcacct|admin)-[A-Za-z0-9_-]{32,}|[A-Za-z0-9]{48}(?![A-Za-z0-9]))"#),
  Rule(.npmToken, ["npm_", "_authToken="], #"(?<![A-Za-z0-9_])npm_[A-Za-z0-9]{36}(?![A-Za-z0-9])|_authToken=(?!npm_)[A-Za-z0-9_-]{20,}"#),
  Rule(.sendgridKey, ["SG."], #"(?<![A-Za-z0-9_])SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}"#),
  Rule(.azureKey, ["AccountKey="], #"AccountKey=[A-Za-z0-9+/]{86}=="#),
]

private let keyHeaderAtEnd = try! NSRegularExpression(pattern: keyHeader + #"(?:\\[rn]|[\s"'+,])*$"#)

private let privateKeyWords = Array("PRIVATE KEY".utf8)

private func holds(_ line: ArraySlice<UInt8>, _ needle: [UInt8]) -> Bool {
  line.withUnsafeBytes { hay in needle.withUnsafeBytes { memmem(hay.baseAddress, hay.count, $0.baseAddress, $0.count) != nil } }
}

private func fingerprint<Bytes: Sequence<UInt8>>(_ value: Bytes) -> String {
  SHA256.hash(data: Data(value)).prefix(8).map { String(format: "%02x", $0) }.joined()
}

// A made-up value in documentation: one marked as an example, or one character over and over.
private func isPlaceholder(_ value: String) -> Bool { value.contains("EXAMPLE") || Set(value.suffix(16)).count < 5 }

// The secrets in one line. A value goes no further than this: only its mark is passed on.
func lineSecrets(_ line: ArraySlice<UInt8>) -> [(kind: SecretKind, mark: String)] {
  var found: [(SecretKind, String)] = []
  var text: String?
  for rule in rules where rule.needles.contains(where: { holds(line, $0) }) {
    let value = text ?? String(decoding: line, as: UTF8.self)
    text = value
    for match in rule.pattern.matches(in: value, range: NSRange(value.startIndex..., in: value)) {
      guard let range = Range(match.range, in: value), !isPlaceholder(String(value[range])) else { continue }
      found.append((rule.kind, fingerprint(value[range].utf8)))
    }
  }
  return found
}

func endsWithKeyHeader(_ line: ArraySlice<UInt8>) -> Bool {
  guard holds(line, privateKeyWords) else { return false }
  let text = String(decoding: line, as: UTF8.self)
  return keyHeaderAtEnd.firstMatch(in: text, range: NSRange(text.startIndex..., in: text)) != nil
}

// The mark of the line under a key's header, when that line is the start of a key.
func keyBodyMark(_ line: ArraySlice<UInt8>) -> String? {
  let trimmed = String(decoding: line, as: UTF8.self).trimmingCharacters(in: CharacterSet(charactersIn: " \t\r\"'+,"))
  let body = trimmed.hasSuffix("\\n") ? String(trimmed.dropLast(2)) : trimmed
  guard body.count >= 32, body.allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || "+/=".contains($0)) }) else { return nil }
  return fingerprint(body.utf8)
}

// What may stand between a key's header and its body.
func isKeyHeaderField(_ line: ArraySlice<UInt8>) -> Bool {
  let text = String(decoding: line, as: UTF8.self).trimmingCharacters(in: .whitespaces)
  return text.isEmpty || ["Proc-Type:", "DEK-Info:", "Version:", "Comment:"].contains { text.hasPrefix($0) }
}

// Whether any line of a patch holds a key or token: added, removed, or only shown around a change.
func patchHoldsSecret(_ patch: String) -> Bool {
  var open = false
  for line in Array(patch.utf8).split(separator: 10, omittingEmptySubsequences: false) {
    let content = line.dropFirst()
    if !lineSecrets(content).isEmpty || (open && keyBodyMark(content) != nil) { return true }
    open = endsWithKeyHeader(content) || (open && isKeyHeaderField(content))
  }
  return false
}

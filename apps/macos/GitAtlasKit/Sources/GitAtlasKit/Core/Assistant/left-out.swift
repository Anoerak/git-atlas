import Foundation

public enum LeftOutReason: String, Sendable { case lock, minified, secret }

private func pattern(_ source: String, ignoreCase: Bool = false) -> Regex<AnyRegexOutput> {
  let base = try! Regex(source).asciiOnlyWordCharacters()
  return ignoreCase ? base.ignoresCase() : base
}

nonisolated(unsafe) private let lock = pattern(#"(^|/)(package-lock\.json|npm-shrinkwrap\.json|yarn\.lock|pnpm-lock\.yaml|composer\.lock|Gemfile\.lock|Cargo\.lock|poetry\.lock|Pipfile\.lock|go\.sum|bun\.lockb?|flake\.lock)\z|\.lock\z"#)
nonisolated(unsafe) private let minified = pattern(#"\.min\.(js|css)\z|\.map\z"#)
nonisolated(unsafe) private let envFile = pattern(#"(^|/)\.env(\.[\w.-]+)?\z"#)
nonisolated(unsafe) private let envSample = pattern(#"\.(example|sample|template|dist)\z"#)
nonisolated(unsafe) private let keyFile = pattern(#"\.(pem|key|p12|pfx|jks|keystore)\z|(^|/)id_(rsa|dsa|ecdsa|ed25519)(\.pub)?\z"#)
nonisolated(unsafe) private let credentials = pattern(#"(^|/)(\.npmrc|\.netrc|\.pypirc|credentials(\.\w+)?|secrets?(\.\w+)?)\z"#, ignoreCase: true)

// Why a staged file is not sent to the model; nil when it is. The same rules as the extension.
public func leftOutReason(_ path: String) -> LeftOutReason? {
  if path.contains(envFile) { return path.contains(envSample) ? nil : .secret }
  if path.contains(keyFile) || path.contains(credentials) { return .secret }
  if path.contains(lock) { return .lock }
  if path.contains(minified) { return .minified }
  return nil
}

public func leftOutText(_ reasons: [LeftOutReason]) -> String {
  let secret = reasons.contains(.secret)
  let bulky = reasons.contains { $0 != .secret }
  if secret && bulky { return String(localized: "lock files, minified files and files that may hold secrets", bundle: .module) }
  return secret ? String(localized: "files that may hold secrets", bundle: .module) : String(localized: "lock files and minified files", bundle: .module)
}

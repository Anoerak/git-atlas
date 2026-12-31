import CryptoKit
import Foundation

// What a commit author's picture is looked up by. Gravatar takes the SHA-256 of the trimmed, lower-cased address, so the address
// itself never leaves the machine. Nothing can be registered there for the noreply address GitHub puts on commits, so for that one
// the key is the account number in it.
public func avatarKey(_ email: String) -> String {
  let normalised = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
  guard normalised.contains("@") else { return "" }
  if let account = noreplyAccount(normalised) { return githubKeyPrefix + account }
  return SHA256.hash(data: Data(normalised.utf8)).map { String(format: "%02x", $0) }.joined()
}

let githubKeyPrefix = "github:"

// `ID+login@users.noreply.github.com`. The older form without a number would need a request to GitHub's API.
private func noreplyAccount(_ address: String) -> String? {
  let parts = address.split(separator: "@", omittingEmptySubsequences: false)
  guard parts.count == 2, parts[1] == "users.noreply.github.com", let plus = parts[0].firstIndex(of: "+") else { return nil }
  let number = parts[0][..<plus]
  guard !number.isEmpty, number.allSatisfy({ ("0"..."9").contains($0) }) else { return nil }
  return String(number)
}

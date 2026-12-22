import CryptoKit
import Foundation

// Gravatar looks pictures up by the SHA-256 of the trimmed, lower-cased address, so the address itself never leaves the machine.
public func avatarKey(_ email: String) -> String {
  let normalised = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
  guard normalised.contains("@") else { return "" }
  return SHA256.hash(data: Data(normalised.utf8)).map { String(format: "%02x", $0) }.joined()
}

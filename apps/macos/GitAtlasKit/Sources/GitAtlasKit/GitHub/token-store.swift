import Foundation
import Security

// Where the sign-in token lives. Never a file: the Keychain in the app, memory in tests.
public protocol TokenStore: Sendable {
  func read(host: String) -> String?
  func save(_ token: String, host: String) throws
  func delete(host: String) throws
}

public struct KeychainError: Error, Sendable { public let status: OSStatus }

public struct KeychainTokenStore: TokenStore {
  private let service: String

  public init(service: String = "Git Atlas") { self.service = service }

  private func query(_ host: String) -> [String: Any] {
    [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service, kSecAttrAccount as String: host]
  }

  public func read(host: String) -> String? {
    var request = query(host)
    request[kSecReturnData as String] = true
    request[kSecMatchLimit as String] = kSecMatchLimitOne
    var item: CFTypeRef?
    guard SecItemCopyMatching(request as CFDictionary, &item) == errSecSuccess, let data = item as? Data else { return nil }
    return String(data: data, encoding: .utf8)
  }

  public func save(_ token: String, host: String) throws {
    let data = Data(token.utf8)
    let status = SecItemUpdate(query(host) as CFDictionary, [kSecValueData as String: data] as CFDictionary)
    if status == errSecSuccess { return }
    guard status == errSecItemNotFound else { throw KeychainError(status: status) }
    var add = query(host)
    add[kSecValueData as String] = data
    add[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
    let added = SecItemAdd(add as CFDictionary, nil)
    if added != errSecSuccess { throw KeychainError(status: added) }
  }

  public func delete(host: String) throws {
    let status = SecItemDelete(query(host) as CFDictionary)
    if status != errSecSuccess && status != errSecItemNotFound { throw KeychainError(status: status) }
  }
}

public final class MemoryTokenStore: TokenStore, @unchecked Sendable {
  private let lock = NSLock()
  private var tokens: [String: String] = [:]

  public init() {}

  public func read(host: String) -> String? { lock.withLock { tokens[host] } }
  public func save(_ token: String, host: String) throws { lock.withLock { tokens[host] = token } }
  public func delete(host: String) throws { _ = lock.withLock { tokens.removeValue(forKey: host) } }
}

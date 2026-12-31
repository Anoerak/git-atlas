import CryptoKit
import Foundation

// Where the account's picture can come from, best first: the Gravatar of the profile's public email, then the picture GitHub shows.
// Neither request carries the token, and nothing but the picture's own address (and a hash of the email for Gravatar) leaves the machine.
public func avatarCandidates(for info: TokenInfo, size: Int) -> [URL] {
  var urls: [URL] = []
  if let email = info.email, let url = gravatarURL(email: email, size: size) { urls.append(url) }
  if let url = avatarURL(info.avatarUrl, size: size) { urls.append(url) }
  return urls
}

// Gravatar looks a picture up by the SHA-256 of the trimmed, lower case email. `d=404` makes "no picture" an error instead of a default image.
public func gravatarURL(email: String, size: Int) -> URL? {
  let normalized = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
  guard !normalized.isEmpty else { return nil }
  let hash = SHA256.hash(data: Data(normalized.utf8)).map { String(format: "%02x", $0) }.joined()
  return gravatarURL(hash: hash, size: size)
}

// The same lookup for a hash that is already made, which is what a graph row carries.
public func gravatarURL(hash: String, size: Int, base: String = "https://gravatar.com/avatar/") -> URL? {
  guard !hash.isEmpty else { return nil }
  return URL(string: "\(base)\(hash)?s=\(size)&d=404")
}

// Where the picture for a graph row's key is: GitHub for the account of a noreply address, else Gravatar.
public func authorPictureURL(key: String, size: Int, gravatar: String = "https://gravatar.com/avatar/",
                             github: String = "https://avatars.githubusercontent.com/u/") -> URL? {
  guard key.hasPrefix(githubKeyPrefix) else { return gravatarURL(hash: key, size: size, base: gravatar) }
  return URL(string: "\(github)\(key.dropFirst(githubKeyPrefix.count))?s=\(size)")
}

// A picture address read from a response, sized for the circle; nil when it is not one to fetch.
public func avatarURL(_ text: String?, size: Int) -> URL? {
  guard let text, var parts = URLComponents(string: text), isFetchable(parts) else { return nil }
  parts.queryItems = (parts.queryItems ?? []).filter { $0.name != "s" } + [URLQueryItem(name: "s", value: String(size))]
  return parts.url
}

// An address read from a response is data: only https is followed, plus http to the machine itself for the local stand-in server.
private func isFetchable(_ parts: URLComponents) -> Bool {
  guard let host = parts.host else { return false }
  if parts.scheme == "https" { return true }
  return parts.scheme == "http" && (host == "127.0.0.1" || host == "localhost")
}

// The first candidate that answers with an image.
public func fetchAvatar(_ candidates: [URL], transport: GitHubTransport = URLSessionTransport()) async -> Data? {
  for url in candidates {
    var request = URLRequest(url: url)
    request.setValue("image/*", forHTTPHeaderField: "Accept")
    request.setValue("git-atlas-macos", forHTTPHeaderField: "User-Agent")
    guard let result = try? await transport.send(request), result.status == 200, !result.body.isEmpty,
          result.headers["content-type"]?.lowercased().hasPrefix("image/") == true else { continue }
    return result.body
  }
  return nil
}

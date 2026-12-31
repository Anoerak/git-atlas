import CoreServices
import CryptoKit
import Foundation

// Newer releases of this app. The repository is public, so it is asked without a token, whatever host the user is signed in to.
// A download is checked against what GitHub lists for the file. Nothing is installed.

public struct AppUpdate: Sendable, Equatable, Codable {
  public let version: String
  // "GitAtlas-1.2.0.zip", its size and the SHA-256 GitHub lists for it.
  public let file: String
  public let size: Int
  public let sha256: String?
  public let download: URL
  public let page: URL
}

public struct UpdateSource: Sendable, Equatable {
  public var api: URL
  public var site: URL

  public init(api: URL = URL(string: "https://api.github.com")!, site: URL = URL(string: "https://github.com")!) {
    self.api = api
    self.site = site
  }
}

private let repository = "Anoerak/git-atlas"
private let userAgent = "git-atlas-macos"
// The app is a few megabytes; a far larger file is not it.
public let largestUpdate = 128 * 1024 * 1024

// Whether the last check is a day old, or in the future after the clock went back.
public func updateIsDue(now: Date, last: Date?) -> Bool {
  guard let last else { return true }
  return now.timeIntervalSince(last) >= 24 * 3600 || last > now
}

// Three numbers, or nil for anything else.
private func versionNumbers(_ text: Substring) -> [Int]? {
  let parts = text.split(separator: ".", omittingEmptySubsequences: false)
  guard parts.count == 3, parts.allSatisfy({ !$0.isEmpty && $0.count < 9 && $0.allSatisfy { ("0"..."9").contains($0) } }) else { return nil }
  return parts.compactMap { Int($0) }
}

public func isNewerVersion(_ version: String, than running: String) -> Bool {
  guard let found = versionNumbers(version[...]), let mine = versionNumbers(running[...]) else { return false }
  return mine.lexicographicallyPrecedes(found)
}

// The newest stable macOS release that holds the download and is newer than the running version. Drafts, pre-releases and the
// releases of the other apps are not looked at.
public func newestUpdate(in releases: JSON, running: String, site: URL = UpdateSource().site) -> AppUpdate? {
  guard let mine = versionNumbers(running[...]) else { return nil }
  var best: (numbers: [Int], update: AppUpdate)?
  for release in releases.array {
    let tag = release["tag_name"].string ?? ""
    guard release["draft"].bool != true, release["prerelease"].bool != true, tag.hasPrefix("macos-v"),
          let numbers = versionNumbers(tag.dropFirst("macos-v".count)), mine.lexicographicallyPrecedes(numbers),
          best.map({ $0.numbers.lexicographicallyPrecedes(numbers) }) ?? true else { continue }
    let version = numbers.map(String.init).joined(separator: ".")
    let file = "GitAtlas-\(version).zip"
    guard let asset = release["assets"].array.first(where: { $0["name"].string == file }),
          // Checked as it is read: a number out of range must not reach Int().
          let size = asset["size"].number, size >= 1, size <= Double(largestUpdate) else { continue }
    // Both addresses are made here from the checked version; none is taken from the answer.
    let base = site.appendingPathComponent("\(repository)/releases")
    best = (numbers, AppUpdate(
      version: version, file: file, size: Int(size), sha256: sha256(listed: asset["digest"].string),
      download: base.appendingPathComponent("download/\(tag)/\(file)"), page: base.appendingPathComponent("tag/\(tag)")))
  }
  return best?.update
}

private func sha256(listed: String?) -> String? {
  guard let listed, listed.hasPrefix("sha256:") else { return nil }
  let hex = listed.dropFirst("sha256:".count).lowercased()
  return hex.count == 64 && hex.allSatisfy(\.isHexDigit) ? String(hex) : nil
}

private func fetch(_ url: URL, accept: String, transport: GitHubTransport) async throws -> Data {
  var request = URLRequest(url: url)
  request.setValue(accept, forHTTPHeaderField: "Accept")
  request.setValue(userAgent, forHTTPHeaderField: "User-Agent")
  let result = try await transport.send(request)
  if let wait = rateLimitWait(headers: result.headers, now: Date()), result.status == 403 || result.status == 429 {
    throw GitHubError.rateLimited(retryAt: Date().addingTimeInterval(wait))
  }
  guard result.status == 200 else { throw GitHubError.api(String(localized: "GitHub returned \(result.status)", bundle: .module)) }
  return result.body
}

public func checkForUpdate(running: String, source: UpdateSource = UpdateSource(),
                           transport: GitHubTransport = URLSessionTransport()) async throws -> AppUpdate? {
  var parts = URLComponents(url: source.api.appendingPathComponent("repos/\(repository)/releases"), resolvingAgainstBaseURL: false)!
  parts.queryItems = [URLQueryItem(name: "per_page", value: "100")]
  let body = try await fetch(parts.url!, accept: "application/vnd.github+json", transport: transport)
  return newestUpdate(in: try JSON(data: body), running: running, site: source.site)
}

private func hex(_ data: Data) -> String {
  SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
}

// Keeps the file in `folder` only when it is the size and SHA-256 GitHub lists, never over another file, and marked as downloaded
// from the web, so that Gatekeeper checks the app that comes out of it.
public func downloadUpdate(_ update: AppUpdate, into folder: URL, transport: GitHubTransport = URLSessionTransport()) async throws -> URL {
  guard let expected = update.sha256 else {
    throw GitHubError.api(String(localized: "GitHub gave no checksum for this file, so it is not fetched.", bundle: .module))
  }
  let stem = (update.file as NSString).deletingPathExtension
  var target = folder.appendingPathComponent(update.file)
  var number = 2
  while FileManager.default.fileExists(atPath: target.path) {
    // Fetched before.
    if let there = try? Data(contentsOf: target), hex(there) == expected {
      try markDownloaded(target, from: update.download)
      return target
    }
    target = folder.appendingPathComponent("\(stem) (\(number)).zip")
    number += 1
  }
  let data = try await fetch(update.download, accept: "application/octet-stream", transport: transport)
  guard data.count == update.size, hex(data) == expected else {
    throw GitHubError.api(String(localized: "The file does not match its checksum, so it was thrown away.", bundle: .module))
  }
  try data.write(to: target, options: .withoutOverwriting)
  do {
    try markDownloaded(target, from: update.download)
  } catch {
    // An unmarked download would be opened unchecked.
    try? FileManager.default.removeItem(at: target)
    throw error
  }
  return target
}

private func markDownloaded(_ file: URL, from source: URL) throws {
  var file = file
  var values = URLResourceValues()
  values.quarantineProperties = [
    kLSQuarantineAgentNameKey as String: "Git Atlas",
    kLSQuarantineTypeKey as String: kLSQuarantineTypeWebDownload as String,
    kLSQuarantineDataURLKey as String: source,
  ]
  try file.setResourceValues(values)
}

import Foundation

private let perPage = 50
private let maxNotificationPages = 6

public enum NotificationPoll: Sendable, Equatable {
  // Nothing changed since the ETag; GitHub asks to wait `interval` seconds before the next call.
  case unchanged(interval: TimeInterval)
  case updated([GithubNotification], etag: String?, interval: TimeInterval)
}

// The inbox as github.com shows it: read and unread, without the ones marked as done. `is_done=false` needs `all=true`,
// otherwise only unread notifications would come back. The first page carries the ETag, so a poll with it costs no rate limit.
public func pollNotifications(_ client: GitHubClient, etag: String? = nil) async throws -> NotificationPoll {
  var url: URL? = client.resolve("/notifications?all=true&is_done=false&per_page=\(perPage)")
  var found: [GithubNotification] = []
  var firstEtag: String?
  var interval: TimeInterval = 60
  for page in 0..<maxNotificationPages {
    guard let current = url else { break }
    let result = try await client.restGet(current, etag: page == 0 ? etag : nil)
    if page == 0 {
      interval = result.headers["x-poll-interval"].flatMap(Double.init) ?? 60
      if result.notModified { return .unchanged(interval: interval) }
      firstEtag = result.headers["etag"]
    }
    found += result.body.array.compactMap(mapNotification)
    url = result.next
  }
  return .updated(found, etag: firstEtag, interval: interval)
}

public func markNotificationRead(_ client: GitHubClient, id: String) async throws {
  try await client.restSend("PATCH", client.resolve("/notifications/threads/\(urlEscaped(id))"))
}

// "Done" takes the thread out of the inbox, like the check mark on github.com.
public func markNotificationDone(_ client: GitHubClient, id: String) async throws {
  try await client.restSend("DELETE", client.resolve("/notifications/threads/\(urlEscaped(id))"))
}

// Mute: GitHub stops notifying about the thread, which is what "ignore" does on github.com.
public func muteNotificationThread(_ client: GitHubClient, id: String) async throws {
  try await client.restSend("PUT", client.resolve("/notifications/threads/\(urlEscaped(id))/subscription"), body: .object(["ignored": .bool(true)]))
}

public func markAllNotificationsRead(_ client: GitHubClient, now: Date) async throws {
  try await client.restSend("PUT", client.resolve("/notifications"), body: .object(["last_read_at": .string(now.formatted(.iso8601))]))
}

// Like encodeURIComponent: a slash in an id must not become a path separator.
private let unreserved = CharacterSet.alphanumerics.union(CharacterSet(charactersIn: "-._~"))
private func urlEscaped(_ text: String) -> String { text.addingPercentEncoding(withAllowedCharacters: unreserved) ?? text }

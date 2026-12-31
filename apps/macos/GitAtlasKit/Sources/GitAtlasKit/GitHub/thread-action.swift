import Foundation

// A link under a review thread on the conversation page. The page is built from text other people wrote, so a link counts only
// with the key the app gave this page, which they cannot know.
public enum ThreadAction: String, Sendable { case reply, resolve, unresolve }

private let threadScheme = "gitatlas-thread"

public func threadActionURL(_ action: ThreadAction, threadId: String, key: String) -> String {
  var parts = URLComponents()
  parts.scheme = threadScheme
  parts.host = action.rawValue
  parts.queryItems = [URLQueryItem(name: "id", value: threadId), URLQueryItem(name: "key", value: key)]
  return parts.string ?? ""
}

public func threadAction(from url: URL, key: String) -> (action: ThreadAction, threadId: String)? {
  guard !key.isEmpty, let parts = URLComponents(url: url, resolvingAgainstBaseURL: false), parts.scheme == threadScheme,
    let action = parts.host.flatMap(ThreadAction.init(rawValue:)),
    parts.queryItems?.first(where: { $0.name == "key" })?.value == key,
    let id = parts.queryItems?.first(where: { $0.name == "id" })?.value, !id.isEmpty
  else { return nil }
  return (action, id)
}

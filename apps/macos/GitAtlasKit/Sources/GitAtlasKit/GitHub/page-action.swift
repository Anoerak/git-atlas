import Foundation

// A link of the app's own on the conversation page. The page is built from text other people wrote, so a link counts only with
// the key the app gave this page, which they cannot know.
public enum PageAction: String, Sendable { case reply, resolve, unresolve, edit, delete, react, unreact }

// What such a link asks for: `id` is a review thread for the first three, else a comment or the pull request itself.
public struct PageRequest: Equatable, Sendable {
  public var action: PageAction
  public var id: String
  // Only for react and unreact.
  public var reaction: ReactionKind?
}

private let pageScheme = "gitatlas-action"

public func pageActionURL(_ action: PageAction, id: String, key: String, reaction: ReactionKind? = nil) -> String {
  var parts = URLComponents()
  parts.scheme = pageScheme
  parts.host = action.rawValue
  parts.queryItems = [URLQueryItem(name: "id", value: id), URLQueryItem(name: "key", value: key)]
    + (reaction.map { [URLQueryItem(name: "content", value: $0.rawValue)] } ?? [])
  return parts.string ?? ""
}

public func pageAction(from url: URL, key: String) -> PageRequest? {
  guard !key.isEmpty, let parts = URLComponents(url: url, resolvingAgainstBaseURL: false), parts.scheme == pageScheme,
    let action = parts.host.flatMap(PageAction.init(rawValue:)),
    parts.queryItems?.first(where: { $0.name == "key" })?.value == key,
    let id = parts.queryItems?.first(where: { $0.name == "id" })?.value, !id.isEmpty
  else { return nil }
  let reaction = parts.queryItems?.first(where: { $0.name == "content" })?.value.flatMap(ReactionKind.init(rawValue:))
  if (action == .react || action == .unreact) && reaction == nil { return nil }
  return PageRequest(action: action, id: id, reaction: reaction)
}

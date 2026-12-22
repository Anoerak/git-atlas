import AppKit
import GitAtlasKit

// Pictures by address, fetched once. An address that gave no picture is remembered too, so a long list does not ask again. No token is sent.
@MainActor
final class AvatarStore {
  static let shared = AvatarStore()
  private var images: [URL: NSImage] = [:]
  private var missing: Set<URL> = []
  private var pending: [URL: Task<NSImage?, Never>] = [:]

  func image(_ url: URL) async -> NSImage? {
    if let image = images[url] { return image }
    if missing.contains(url) { return nil }
    if let task = pending[url] { return await task.value }
    let task = Task<NSImage?, Never> {
      guard let data = await fetchAvatar([url]) else { return nil }
      return NSImage(data: data)
    }
    pending[url] = task
    let image = await task.value
    pending[url] = nil
    if let image { images[url] = image } else { missing.insert(url) }
    return image
  }
}

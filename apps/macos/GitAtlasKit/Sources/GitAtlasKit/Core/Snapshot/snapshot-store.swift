import Foundation

// The app group folder both processes share. The team prefix comes from each bundle's Info.plist ($(TeamIdentifierPrefix)),
// so no team id is stored in the sources. The sandboxed extension reads here; only the app writes the snapshot.
public enum SharedStore {
  public static let groupName = "dev.gitatlas.GitAtlas"

  public static func directory(bundle: Bundle = .main) -> URL? {
    guard let prefix = bundle.object(forInfoDictionaryKey: "GitAtlasTeamPrefix") as? String, !prefix.isEmpty else { return nil }
    return FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: prefix + groupName)
  }

  public static func snapshotURL(bundle: Bundle = .main) -> URL? { directory(bundle: bundle)?.appendingPathComponent("snapshot.json") }
  public static func quietURL(bundle: Bundle = .main) -> URL? { directory(bundle: bundle)?.appendingPathComponent("quiet.json") }

  public static func readSnapshot(bundle: Bundle = .main) -> WidgetSnapshot? {
    guard let url = snapshotURL(bundle: bundle), let data = try? Data(contentsOf: url) else { return nil }
    return decodeSnapshot(data)
  }

  public static func writeSnapshot(_ data: Data, bundle: Bundle = .main) throws {
    guard let url = snapshotURL(bundle: bundle) else { throw CocoaError(.fileNoSuchFile) }
    try data.write(to: url, options: .atomic)
  }
}

// "Quiet for 1 hour": the control writes it, the app reads it before it shows a notice or a banner.
public struct QuietState: Codable, Equatable, Sendable {
  public var until: Date?

  public init(until: Date?) { self.until = until }

  public func isQuiet(at now: Date) -> Bool { until.map { $0 > now } ?? false }

  public static func read(bundle: Bundle = .main) -> QuietState { read(at: SharedStore.quietURL(bundle: bundle)) }
  public func write(bundle: Bundle = .main) { write(to: SharedStore.quietURL(bundle: bundle)) }

  // A missing or damaged file is not quiet.
  public static func read(at url: URL?) -> QuietState {
    guard let url, let data = try? Data(contentsOf: url) else { return QuietState(until: nil) }
    let decoder = JSONDecoder()
    decoder.dateDecodingStrategy = .iso8601
    return (try? decoder.decode(QuietState.self, from: data)) ?? QuietState(until: nil)
  }

  public func write(to url: URL?) {
    guard let url else { return }
    let encoder = JSONEncoder()
    encoder.dateEncodingStrategy = .iso8601
    if let data = try? encoder.encode(self) { try? data.write(to: url, options: .atomic) }
  }
}

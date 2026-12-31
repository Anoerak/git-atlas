import SwiftUI
import WidgetKit

// Pieces shared by every widget. Status is told by shape (check, cross, dotted circle), never by colour alone, because the
// accented rendering draws everything in one tint.
public enum WidgetInk {
  public static let passing = Color.green
  public static let failing = Color.red
  public static let running = Color.orange
  public static let accent = Color(red: 0.04, green: 0.52, blue: 1.0)
  public static let unread = Color(red: 0.04, green: 0.52, blue: 1.0)
}

public struct WidgetHeader: View {
  var symbol: String
  var title: String
  var trailing: String?
  var tint: Color?

  public init(symbol: String, title: String, trailing: String? = nil, tint: Color? = nil) {
    self.symbol = symbol
    self.title = title
    self.trailing = trailing
    self.tint = tint
  }

  public var body: some View {
    HStack(spacing: 5) {
      Image(systemName: symbol).font(.system(size: 11, weight: .semibold)).foregroundStyle(tint ?? .secondary)
      Text(title).font(.system(size: 12, weight: .semibold)).foregroundStyle(tint ?? .primary).lineLimit(1)
      Spacer(minLength: 4)
      if let trailing { Text(trailing).font(.system(size: 11)).foregroundStyle(.secondary).lineLimit(1) }
    }
  }
}

public struct ChecksGlyph: View {
  var state: ChecksState
  public init(_ state: ChecksState) { self.state = state }

  public var body: some View {
    switch state {
    case .success: Image(systemName: "checkmark.circle").foregroundStyle(WidgetInk.passing)
    case .failure: Image(systemName: "xmark.circle").foregroundStyle(WidgetInk.failing)
    case .pending: Image(systemName: "circle.dotted").foregroundStyle(WidgetInk.running)
    case .none: Image(systemName: "minus.circle").foregroundStyle(.tertiary)
    }
  }
}

public struct CheckItemGlyph: View {
  var status: CheckStatus
  public init(_ status: CheckStatus) { self.status = status }

  public var body: some View {
    switch status {
    case .passed: Image(systemName: "checkmark.circle").foregroundStyle(WidgetInk.passing)
    case .failed: Image(systemName: "xmark.circle").foregroundStyle(WidgetInk.failing)
    case .running: Image(systemName: "circle.dotted").foregroundStyle(WidgetInk.running)
    case .queued: Image(systemName: "circle").foregroundStyle(.tertiary)
    }
  }
}

public struct InitialsDot: View {
  var name: String
  var size: CGFloat
  public init(_ name: String, size: CGFloat = 16) { self.name = name; self.size = size }

  private static let colors: [Color] = [.orange, .purple, .teal, .blue, .pink, .indigo, .mint, .brown]

  public var body: some View {
    // A stable colour per name: the same person is the same colour in every widget.
    let index = name.unicodeScalars.reduce(0) { ($0 &* 31 &+ Int($1.value)) & 0xFFFF } % Self.colors.count
    Text(initials(name)).font(.system(size: size * 0.5, weight: .bold)).foregroundStyle(.white)
      .frame(width: size, height: size).background(Self.colors[index], in: Circle())
  }
}

public func initials(_ name: String) -> String {
  let words = name.split(whereSeparator: { $0 == " " || $0 == "-" || $0 == "_" })
  let letters = words.count > 1 ? [words[0].first, words.last?.first] : [words.first?.first, words.first.flatMap { $0.dropFirst().first }]
  let text = letters.compactMap { $0 }.map(String.init).joined().uppercased()
  return text.isEmpty ? "?" : text
}

public struct ProgressRing: View {
  var done: Int
  var total: Int
  var failing: Bool
  var line: CGFloat

  public init(done: Int, total: Int, failing: Bool = false, line: CGFloat = 6) {
    self.done = done
    self.total = total
    self.failing = failing
    self.line = line
  }

  public var body: some View {
    ZStack {
      Circle().stroke(.quaternary, lineWidth: line)
      Circle().trim(from: 0, to: total > 0 ? CGFloat(done) / CGFloat(total) : 0)
        .stroke(failing ? WidgetInk.failing : WidgetInk.running, style: StrokeStyle(lineWidth: line, lineCap: .round))
        .rotationEffect(.degrees(-90)).widgetAccentable()
      Text("\(done)/\(total)").font(.system(size: 13, weight: .semibold)).monospacedDigit()
    }
  }
}

public struct WidgetEmpty: View {
  var symbol: String
  var title: String
  var detail: String
  public init(symbol: String, title: String, detail: String) { self.symbol = symbol; self.title = title; self.detail = detail }

  public var body: some View {
    VStack(alignment: .leading, spacing: 6) {
      Image(systemName: symbol).font(.system(size: 18)).foregroundStyle(.secondary)
      Text(title).font(.system(size: 13, weight: .semibold))
      Text(detail).font(.system(size: 11)).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}

public func updatedText(_ snapshot: WidgetSnapshot, now: Date) -> String {
  guard snapshot.generatedAt > .distantPast else { return String(localized: "not updated yet", bundle: .module) }
  let seconds = max(0, Int(now.timeIntervalSince(snapshot.generatedAt)))
  switch seconds {
  case ..<60: return String(localized: "updated just now", bundle: .module)
  case ..<3600: return String(localized: "updated \(seconds / 60) min ago", bundle: .module)
  case ..<86400: return String(localized: "updated \(seconds / 3600) h ago", bundle: .module)
  default: return String(localized: "updated \(seconds / 86400) d ago", bundle: .module)
  }
}

// "2 min ago" for a header, nothing before the first snapshot.
public func updatedShort(_ snapshot: WidgetSnapshot, now: Date) -> String? {
  guard snapshot.generatedAt > .distantPast else { return nil }
  let minutes = max(0, Int(now.timeIntervalSince(snapshot.generatedAt) / 60))
  return minutes < 1 ? String(localized: "just now", bundle: .module) : minutes < 60 ? String(localized: "\(minutes) min ago", bundle: .module) : String(localized: "\(minutes / 60) h ago", bundle: .module)
}

public func fetchedText(_ repo: WidgetRepo, now: Date) -> String {
  guard let at = repo.fetchedAt else { return String(localized: "never fetched", bundle: .module) }
  let seconds = max(0, Int(now.timeIntervalSince1970 - at / 1000))
  switch seconds {
  case ..<60: return String(localized: "fetched just now", bundle: .module)
  case ..<3600: return String(localized: "fetched \(seconds / 60) min ago", bundle: .module)
  case ..<86400: return String(localized: "fetched \(seconds / 3600) h ago", bundle: .module)
  default: return String(localized: "fetched \(seconds / 86400) d ago", bundle: .module)
  }
}

public func checksProgress(_ counts: CheckCounts?) -> (done: Int, total: Int)? {
  guard let counts else { return nil }
  let total = counts.passed + counts.failed + counts.pending
  return total > 0 ? (counts.passed + counts.failed, total) : nil
}

// A Link in a widget row. An image renderer cannot draw a Link, so the debug renderer turns links off.
public struct LinksEnabledKey: EnvironmentKey { public static let defaultValue = true }

public extension EnvironmentValues {
  var widgetLinks: Bool {
    get { self[LinksEnabledKey.self] }
    set { self[LinksEnabledKey.self] = newValue }
  }
}

public struct WidgetLink<Content: View>: View {
  @Environment(\.widgetLinks) private var enabled
  var destination: URL
  var content: Content

  public init(_ destination: URL, @ViewBuilder content: () -> Content) {
    self.destination = destination
    self.content = content()
  }

  public var body: some View {
    if enabled { Link(destination: destination) { content } } else { content }
  }
}

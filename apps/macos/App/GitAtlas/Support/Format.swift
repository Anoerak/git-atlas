import Foundation
import GitAtlasKit

// The clock the whole app reads, so a screenshot can be taken against a fixed moment (debug builds only).
enum AppClock {
  static var now: Date {
    #if DEBUG
    if let text = ProcessInfo.processInfo.environment["GITATLAS_NOW"] {
      let parser = DateFormatter()
      parser.locale = Locale(identifier: "en_US_POSIX")
      parser.dateFormat = "yyyy-MM-dd'T'HH:mm:ss"
      if let date = parser.date(from: text) { return date }
    }
    #endif
    return Date()
  }
}

enum Format {
  // For a column: "now", "12 min", "3 h", "Yesterday", "17 Dec".
  static func age(_ epochSeconds: Int, now: Date = AppClock.now) -> String {
    ageText(Date(timeIntervalSince1970: Double(epochSeconds)), now: now, style: .column)
  }

  // The same from a GitHub timestamp.
  static func age(_ timestamp: String, now: Date = AppClock.now) -> String {
    parseTimestamp(timestamp).map { ageText($0, now: now, style: .column) } ?? ""
  }

  // For a sentence: "12 min ago", "3 h ago", "yesterday", "on 17 Dec".
  static func ago(_ epochSeconds: Int, now: Date = AppClock.now) -> String {
    ageText(Date(timeIntervalSince1970: Double(epochSeconds)), now: now, style: .sentence)
  }

  // "Tue, 15 Dec 2026, 16:25"
  static func absolute(_ epochSeconds: Int) -> String {
    let formatter = DateFormatter()
    formatter.locale = Locale(identifier: "en_GB")
    formatter.dateFormat = "EEE, d MMM yyyy, HH:mm"
    return formatter.string(from: Date(timeIntervalSince1970: Double(epochSeconds)))
  }

  // "fetched 2 min ago", from epoch milliseconds.
  static func fetched(_ epochMillis: Double?, now: Date = AppClock.now) -> String {
    guard let epochMillis else { return String(localized: "never fetched") }
    let seconds = max(0, Int(now.timeIntervalSince1970 - epochMillis / 1000))
    switch seconds {
    case ..<60: return String(localized: "fetched just now")
    case ..<3600: return String(localized: "fetched \(seconds / 60) min ago")
    case ..<86400: return String(localized: "fetched \(seconds / 3600) h ago")
    default: return String(localized: "fetched \(seconds / 86400) d ago")
    }
  }

  // "refreshed 2 min ago", from the moment of the last refresh.
  static func refreshed(_ date: Date?, now: Date = AppClock.now) -> String {
    guard let date else { return String(localized: "not refreshed yet") }
    let seconds = max(0, Int(now.timeIntervalSince(date)))
    switch seconds {
    case ..<60: return String(localized: "refreshed just now")
    case ..<3600: return String(localized: "refreshed \(seconds / 60) min ago")
    case ..<86400: return String(localized: "refreshed \(seconds / 3600) h ago")
    default: return String(localized: "refreshed \(seconds / 86400) d ago")
    }
  }

  // "Mira Kovac" becomes "Mira K."
  static func shortName(_ name: String) -> String {
    let words = name.split(separator: " ")
    guard words.count > 1, let last = words.last?.first else { return name }
    return "\(words[0]) \(last)."
  }

  static func initials(_ name: String) -> String {
    let words = name.split(separator: " ")
    let letters = words.count > 1 ? [words[0].first, words.last?.first] : [words.first?.first]
    let text = letters.compactMap { $0 }.map(String.init).joined().uppercased()
    return text.isEmpty ? "?" : text
  }

  static func files(_ count: Int) -> String { String(localized: "\(count) files") }
  static func commits(_ count: Int) -> String { String(localized: "\(count) commits") }
  static func changes(_ count: Int) -> String { String(localized: "\(count) changes") }
  static func branches(_ count: Int) -> String { String(localized: "\(count) branches") }
  static func notifications(_ count: Int) -> String { String(localized: "\(count) notifications") }
}

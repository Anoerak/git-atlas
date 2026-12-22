import Foundation
import Testing
@testable import GitAtlasKit

struct AgeTextTests {
  private var calendar: Calendar {
    var calendar = Calendar(identifier: .gregorian)
    calendar.timeZone = TimeZone(identifier: "UTC")!
    return calendar
  }

  private func text(_ iso: String, _ style: AgeStyle) -> String {
    let moment = ISO8601DateFormatter().date(from: iso)!
    let now = ISO8601DateFormatter().date(from: "2026-12-22T09:00:00Z")!
    return ageText(moment, now: now, style: style, calendar: calendar, locale: Locale(identifier: "en_GB"))
  }

  @Test func columnWords() {
    #expect(text("2026-12-22T08:59:40Z", .column) == "now")
    #expect(text("2026-12-22T08:55:00Z", .column) == "5 min")
    #expect(text("2026-12-22T06:00:00Z", .column) == "3 h")
    #expect(text("2026-12-21T22:00:00Z", .column) == "Yesterday")
    #expect(text("2026-12-17T10:00:00Z", .column) == "17 Dec")
    #expect(text("2025-12-15T10:00:00Z", .column) == "15 Dec 2025")
  }

  @Test func sentenceWords() {
    #expect(text("2026-12-22T08:59:40Z", .sentence) == "just now")
    #expect(text("2026-12-22T08:55:00Z", .sentence) == "5 min ago")
    #expect(text("2026-12-22T06:00:00Z", .sentence) == "3 h ago")
    #expect(text("2026-12-21T22:00:00Z", .sentence) == "yesterday")
    #expect(text("2026-12-17T10:00:00Z", .sentence) == "on 17 Dec")
  }

  @Test func aMomentInTheFutureIsNow() {
    #expect(text("2026-12-22T09:05:00Z", .column) == "now")
    #expect(text("2026-12-23T09:05:00Z", .column) == "now")
  }
}

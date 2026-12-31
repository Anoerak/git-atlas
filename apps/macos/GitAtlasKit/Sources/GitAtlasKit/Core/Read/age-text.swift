import Foundation

public enum AgeStyle: Sendable { case column, sentence }

// How long ago a moment was, in the app's words: "now", "12 min", "3 h", "Yesterday", then the date, with the year only when it is another one.
// A sentence reads "just now", "12 min ago", "3 h ago", "yesterday", "on 17 Dec". There are no days, weeks or months.
public func ageText(_ date: Date, now: Date, style: AgeStyle, calendar: Calendar = .current, locale: Locale = .current) -> String {
  let sentence = style == .sentence
  let elapsed = now.timeIntervalSince(date)
  if elapsed < 60 { return sentence ? String(localized: "just now", bundle: .module) : String(localized: "now", bundle: .module) }
  if elapsed < 3600 { let minutes = Int(elapsed / 60)
    return sentence ? String(localized: "\(minutes) min ago", bundle: .module) : String(localized: "\(minutes) min", bundle: .module) }
  let days = calendar.dateComponents([.day], from: calendar.startOfDay(for: date), to: calendar.startOfDay(for: now)).day ?? 0
  let hours = Int(elapsed / 3600)
  if days <= 0 { return sentence ? String(localized: "\(hours) h ago", bundle: .module) : String(localized: "\(hours) h", bundle: .module) }
  if days == 1 { return sentence ? String(localized: "yesterday", bundle: .module) : String(localized: "Yesterday", bundle: .module) }
  var format = Date.FormatStyle(locale: locale, calendar: calendar, timeZone: calendar.timeZone).day().month(.abbreviated)
  if !calendar.isDate(date, equalTo: now, toGranularity: .year) { format = format.year() }
  let day = date.formatted(format)
  return sentence ? String(localized: "on \(day)", bundle: .module) : day
}

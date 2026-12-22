import Foundation

public enum AgeStyle: Sendable { case column, sentence }

// How long ago a moment was, in the app's words: "now", "12 min", "3 h", "Yesterday", then the date, with the year only when it is another one.
// A sentence reads "just now", "12 min ago", "3 h ago", "yesterday", "on 17 Dec". There are no days, weeks or months.
public func ageText(_ date: Date, now: Date, style: AgeStyle, calendar: Calendar = .current, locale: Locale = .current) -> String {
  let sentence = style == .sentence
  let elapsed = now.timeIntervalSince(date)
  if elapsed < 60 { return sentence ? "just now" : "now" }
  if elapsed < 3600 { return "\(Int(elapsed / 60)) min" + (sentence ? " ago" : "") }
  let days = calendar.dateComponents([.day], from: calendar.startOfDay(for: date), to: calendar.startOfDay(for: now)).day ?? 0
  if days <= 0 { return "\(Int(elapsed / 3600)) h" + (sentence ? " ago" : "") }
  if days == 1 { return sentence ? "yesterday" : "Yesterday" }
  var format = Date.FormatStyle(locale: locale, calendar: calendar, timeZone: calendar.timeZone).day().month(.abbreviated)
  if !calendar.isDate(date, equalTo: now, toGranularity: .year) { format = format.year() }
  return (sentence ? "on " : "") + date.formatted(format)
}

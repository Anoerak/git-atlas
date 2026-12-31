import Foundation

public struct Bucket: Equatable, Sendable {
  // Smaller is newer, so a heading is only drawn when the rank grows.
  public var rank: Int
  public var label: String
}

private let firstMonthRank = 3
private let dayMs = 86_400_000.0

private func startOfDay(_ ms: Double) -> Double {
  Calendar.current.startOfDay(for: Date(timeIntervalSince1970: ms / 1000)).timeIntervalSince1970 * 1000
}

// The heading a commit date falls under: Today, Yesterday, Last 7 days, then the month.
public func bucketOf(_ epochSeconds: Int, now: Date, locale: Locale = .current) -> Bucket {
  let nowMs = now.timeIntervalSince1970 * 1000
  let day = startOfDay(Double(epochSeconds) * 1000)
  let days = ((startOfDay(nowMs) - day) / dayMs).rounded()
  if days <= 0 { return Bucket(rank: 0, label: String(localized: "Today", bundle: .module)) }
  if days == 1 { return Bucket(rank: 1, label: String(localized: "Yesterday", bundle: .module)) }
  if days < 7 { return Bucket(rank: 2, label: String(localized: "Last 7 days", bundle: .module)) }
  let calendar = Calendar.current
  let date = Date(timeIntervalSince1970: day / 1000)
  let (d, n) = (calendar.dateComponents([.year, .month], from: date), calendar.dateComponents([.year, .month], from: now))
  let monthsBack = (n.year! - d.year!) * 12 + n.month! - d.month!
  let formatter = DateFormatter()
  formatter.locale = locale
  formatter.setLocalizedDateFormatFromTemplate("MMMM")
  let month = formatter.string(from: date)
  if monthsBack <= 0 { return Bucket(rank: firstMonthRank, label: String(localized: "Earlier in \(month)", bundle: .module)) }
  return Bucket(rank: firstMonthRank + monthsBack, label: d.year == n.year ? month : "\(month) \(d.year!)")
}

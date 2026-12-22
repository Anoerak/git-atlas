export type TimeStyle = 'long' | 'short'

const MINUTE = 60
const HOUR = 3600
const DAY = 86400
const WEEK = 7 * DAY
const MONTH = 30 * DAY
const YEAR = 365 * DAY

const UNITS: { limit: number; size: number; long: string; short: string }[] = [
  { limit: HOUR, size: MINUTE, long: 'minute', short: 'm' },
  { limit: DAY, size: HOUR, long: 'hour', short: 'h' },
  { limit: WEEK, size: DAY, long: 'day', short: 'd' },
  { limit: MONTH, size: WEEK, long: 'week', short: 'w' },
  { limit: YEAR, size: MONTH, long: 'month', short: 'mo' },
  { limit: Infinity, size: YEAR, long: 'year', short: 'y' },
]

export function relativeTime(epochSeconds: number, nowMs: number, style: TimeStyle = 'long'): string {
  const elapsed = Math.max(0, Math.floor(nowMs / 1000) - epochSeconds)
  if (elapsed < MINUTE) return style === 'long' ? 'just now' : 'now'
  const unit = UNITS.find((candidate) => elapsed < candidate.limit)!
  const amount = Math.round(elapsed / unit.size)
  return style === 'short' ? `${amount}${unit.short} ago` : `${amount} ${unit.long}${amount === 1 ? '' : 's'} ago`
}

export function absoluteTime(epochSeconds: number, locale?: string): string {
  const date = new Date(epochSeconds * 1000)
  const day = date.toLocaleDateString(locale, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' })
  const time = date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })
  return `${day}, ${time}`
}

// A date for a table cell: day and time this year, day and year before that.
export function shortDate(epochSeconds: number, nowMs: number, locale?: string): string {
  const date = new Date(epochSeconds * 1000)
  if (date.getFullYear() !== new Date(nowMs).getFullYear()) return date.toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric' })
  const day = date.toLocaleDateString(locale, { day: 'numeric', month: 'short' })
  return `${day}, ${date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })}`
}

// The time of a commit as the table shows it, in the style the settings choose.
export function rowTime(epochSeconds: number, nowMs: number, dates: 'relative' | 'absolute', style: TimeStyle): string {
  return dates === 'absolute' ? shortDate(epochSeconds, nowMs) : relativeTime(epochSeconds, nowMs, style)
}

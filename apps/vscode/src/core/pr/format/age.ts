const MINUTE_MS = 60_000
const HOUR_MS = 60 * MINUTE_MS
const DAY_MS = 24 * HOUR_MS

export function formatAge(isoTimestamp: string, now: Date): string {
  const elapsed = now.getTime() - new Date(isoTimestamp).getTime()
  if (Number.isNaN(elapsed)) return ''
  const clamped = Math.max(0, elapsed)
  if (clamped < HOUR_MS) return `${Math.floor(clamped / MINUTE_MS)}m`
  if (clamped < DAY_MS) return `${Math.floor(clamped / HOUR_MS)}h`
  return `${Math.floor(clamped / DAY_MS)}d`
}

export function formatClock(date: Date): string {
  const pad = (value: number): string => String(value).padStart(2, '0')
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`
}

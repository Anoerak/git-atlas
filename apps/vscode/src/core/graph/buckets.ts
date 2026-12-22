const DAY_MS = 86_400_000
const WEEK_DAYS = 7
const FIRST_MONTH_RANK = 3

export interface Bucket {
  // Smaller is newer, so a heading is only drawn when the rank grows.
  rank: number
  label: string
}

const startOfDay = (ms: number): number => new Date(ms).setHours(0, 0, 0, 0)

// The heading a commit date falls under: Today, Yesterday, Last 7 days, then the month.
export function bucketOf(epochSeconds: number, nowMs: number, locale?: string): Bucket {
  const day = startOfDay(epochSeconds * 1000)
  const days = Math.round((startOfDay(nowMs) - day) / DAY_MS)
  if (days <= 0) return { rank: 0, label: 'Today' }
  if (days === 1) return { rank: 1, label: 'Yesterday' }
  if (days < WEEK_DAYS) return { rank: 2, label: 'Last 7 days' }
  const date = new Date(day)
  const now = new Date(nowMs)
  const monthsBack = (now.getFullYear() - date.getFullYear()) * 12 + now.getMonth() - date.getMonth()
  const month = date.toLocaleDateString(locale, { month: 'long' })
  if (monthsBack <= 0) return { rank: FIRST_MONTH_RANK, label: `Earlier in ${month}` }
  return { rank: FIRST_MONTH_RANK + monthsBack, label: date.getFullYear() === now.getFullYear() ? month : `${month} ${date.getFullYear()}` }
}

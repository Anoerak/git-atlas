import type { NewsItem, NewsKind } from '../model/news.ts'
import { reasonText } from './notification-text.ts'

export interface Toast {
  message: string
  severity: 'info' | 'warning'
  // Set when the toast is about one item, so it can offer to open it.
  single: NewsItem | undefined
}

const shortRepo = (repo: string): string => repo.split('/').pop() ?? repo

function label(item: NewsItem): string {
  const name = item.number === undefined ? item.title : `#${item.number} ${item.title}`
  return `${name} (${shortRepo(item.repo)})`
}

const SINGLE: Record<NewsKind, (item: NewsItem) => string> = {
  reviewRequested: (item) => `Review requested: ${label(item)}`,
  checksFailing: (item) => `Checks are failing: ${label(item)}`,
  changesRequested: (item) => `Changes requested: ${label(item)}`,
  unreadNotification: (item) => `New notification: ${label(item)}${item.notification ? `, ${reasonText(item.notification.reason)}` : ''}`,
}

const COUNT: Record<NewsKind, (count: number) => string> = {
  reviewRequested: (count) => `${count} review ${count === 1 ? 'request' : 'requests'}`,
  checksFailing: (count) => `${count} with failing checks`,
  changesRequested: (count) => `${count} with changes requested`,
  unreadNotification: (count) => `${count} ${count === 1 ? 'notification' : 'notifications'}`,
}

const ORDER: readonly NewsKind[] = ['reviewRequested', 'checksFailing', 'changesRequested', 'unreadNotification']

// One popup however many items are new, so a burst does not turn into a stack of them.
export function describeNews(items: readonly NewsItem[]): Toast | undefined {
  const [first] = items
  if (!first) return undefined
  const severity = items.some((item) => item.kind === 'checksFailing' || item.kind === 'changesRequested') ? 'warning' : 'info'
  if (items.length === 1) return { message: SINGLE[first.kind](first), severity, single: first }

  const parts = ORDER.flatMap((kind) => {
    const count = items.filter((item) => item.kind === kind).length
    return count > 0 ? [COUNT[kind](count)] : []
  })
  return { message: `${items.length} new things need you: ${parts.join(', ')}`, severity, single: undefined }
}

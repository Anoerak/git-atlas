import type { GithubNotification } from '../model/notification.ts'
import { asArray, asRecord, asString } from './json.ts'
import type { RestClient } from './rest-client.ts'

const PER_PAGE = 50
const MAX_PAGES = 6

function lastSegment(url: string | undefined): string | undefined {
  return url?.split('/').filter(Boolean).pop()
}

// The subject only carries API URLs, so the page in the browser is rebuilt from the repository's own page.
function webUrlFor(repoPage: string, subjectType: string, subjectUrl: string | undefined): string {
  const last = lastSegment(subjectUrl)
  switch (subjectType) {
    case 'PullRequest':
      return last ? `${repoPage}/pull/${last}` : repoPage
    case 'Issue':
      return last ? `${repoPage}/issues/${last}` : repoPage
    case 'Commit':
      return last ? `${repoPage}/commit/${last}` : repoPage
    case 'CheckSuite':
      return `${repoPage}/actions`
    case 'Release':
      return `${repoPage}/releases`
    case 'Discussion':
      return `${repoPage}/discussions`
    default:
      return repoPage
  }
}

export function mapNotification(node: unknown): GithubNotification | undefined {
  const record = asRecord(node)
  const subject = asRecord(record?.subject)
  const repository = asRecord(record?.repository)
  const id = asString(record?.id)
  const repo = asString(repository?.full_name)
  const repoPage = asString(repository?.html_url)
  if (!record || !id || !repo || !repoPage) return undefined

  const subjectType = asString(subject?.type) ?? 'Unknown'
  const subjectUrl = asString(subject?.url)
  const number = subjectType === 'PullRequest' || subjectType === 'Issue' ? Number(lastSegment(subjectUrl)) : Number.NaN
  return {
    id,
    unread: record.unread === true,
    reason: asString(record.reason) ?? '',
    updatedAt: asString(record.updated_at) ?? '',
    title: asString(subject?.title) ?? '(no title)',
    subjectType,
    repo,
    webUrl: webUrlFor(repoPage, subjectType, subjectUrl),
    number: Number.isInteger(number) && number > 0 ? number : undefined,
  }
}

// The inbox as github.com shows it: read and unread, without the ones marked as done.
// `is_done=false` needs `all=true`, otherwise only unread notifications would come back.
export async function fetchNotifications(client: RestClient): Promise<GithubNotification[]> {
  const query = new URLSearchParams({ all: 'true', is_done: 'false', per_page: String(PER_PAGE) })
  const found: GithubNotification[] = []
  let url: string | undefined = client.resolve(`/notifications?${query}`)
  for (let page = 0; url && page < MAX_PAGES; page += 1) {
    const { body, next }: { body: unknown; next: string | undefined } = await client.get(url)
    for (const node of asArray(body)) {
      const notification = mapNotification(node)
      if (notification) found.push(notification)
    }
    url = next
  }
  return found
}

export function markNotificationRead(client: RestClient, id: string): Promise<void> {
  return client.send('PATCH', client.resolve(`/notifications/threads/${encodeURIComponent(id)}`))
}

// "Done" takes the thread out of the inbox, like the check mark on github.com.
export function markNotificationDone(client: RestClient, id: string): Promise<void> {
  return client.send('DELETE', client.resolve(`/notifications/threads/${encodeURIComponent(id)}`))
}

// Mute: GitHub stops notifying about the thread, which is what "ignore" does on github.com.
export function muteNotificationThread(client: RestClient, id: string): Promise<void> {
  return client.send('PUT', client.resolve(`/notifications/threads/${encodeURIComponent(id)}/subscription`), { ignored: true })
}

export function markAllNotificationsRead(client: RestClient, now: Date): Promise<void> {
  return client.send('PUT', client.resolve('/notifications'), { last_read_at: now.toISOString() })
}

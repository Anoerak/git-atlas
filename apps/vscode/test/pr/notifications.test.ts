import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createRestClient } from '../../src/core/pr/github/rest-client.ts'
import { AuthError, GitHubError, NetworkError, RateLimitError, SamlError } from '../../src/core/pr/github/errors.ts'
import { fetchNotifications, mapNotification, markAllNotificationsRead, markNotificationDone, markNotificationRead } from '../../src/core/pr/github/notifications.ts'
import { notificationDescription, notificationIcon, notificationLabel, notificationTooltip, reasonText } from '../../src/core/pr/format/notification-text.ts'
import { groupNotifications } from '../../src/core/pr/model/notification-groups.ts'
import { DEFAULT_VIEW, describeView, filterNotifications, isFiltering, normalizeView } from '../../src/core/pr/model/notification-view.ts'
import type { GithubNotification } from '../../src/core/pr/model/notification.ts'
import { hoursAgo, NOW } from './fixtures.ts'

// Grouping by date follows the local day, so the fixtures' times only mean "today" in a known time zone.
process.env.TZ = 'Europe/Paris'

function node(id: string, overrides: Record<string, unknown> = {}, repo = 'lumen-labs/harbor-api'): Record<string, unknown> {
  return {
    id,
    unread: true,
    reason: 'review_requested',
    updated_at: hoursAgo(3),
    subject: { title: `Thread ${id}`, type: 'PullRequest', url: `https://api.example.ghe.com/repos/${repo}/pulls/${id}` },
    repository: { full_name: repo, html_url: `https://example.ghe.com/${repo}` },
    ...overrides,
  }
}

function note(overrides: Partial<GithubNotification> = {}): GithubNotification {
  return {
    id: '1', unread: true, reason: 'mention', updatedAt: hoursAgo(3), title: 'Fix the focus ring', subjectType: 'PullRequest',
    repo: 'lumen-labs/copper-ui', webUrl: 'https://example.ghe.com/lumen-labs/copper-ui/pull/7', number: 7, ...overrides,
  }
}

test('a pull request notification gets its page and number', () => {
  const mapped = mapNotification(node('42'))
  assert.equal(mapped?.webUrl, 'https://example.ghe.com/lumen-labs/harbor-api/pull/42')
  assert.equal(mapped?.number, 42)
  assert.equal(mapped?.title, 'Thread 42')
  assert.equal(mapped?.unread, true)
})

test('other subjects map to the closest page; only pull requests and issues have a number', () => {
  const subject = (type: string, url: string) => ({ subject: { title: 't', type, url } })
  const base = 'https://example.ghe.com/lumen-labs/harbor-api'
  assert.equal(mapNotification(node('1', subject('Issue', 'https://api.example.ghe.com/repos/o/r/issues/9')))?.webUrl, `${base}/issues/9`)
  assert.equal(mapNotification(node('1', subject('Commit', 'https://api.example.ghe.com/repos/o/r/commits/abc123')))?.webUrl, `${base}/commit/abc123`)
  assert.equal(mapNotification(node('1', subject('CheckSuite', 'https://api.example.ghe.com/repos/o/r/check-suites/5')))?.webUrl, `${base}/actions`)
  assert.equal(mapNotification(node('1', subject('Release', 'x')))?.webUrl, `${base}/releases`)
  assert.equal(mapNotification(node('1', subject('Whatever', 'x')))?.webUrl, base)
  assert.equal(mapNotification(node('1', subject('Issue', 'https://api.example.ghe.com/repos/o/r/issues/9')))?.number, 9)
  assert.equal(mapNotification(node('1', subject('Commit', 'https://api.example.ghe.com/repos/o/r/commits/abc123')))?.number, undefined)
})

test('malformed notifications are dropped', () => {
  assert.equal(mapNotification(null), undefined)
  assert.equal(mapNotification({ id: '1' }), undefined)
  assert.equal(mapNotification({ ...node('1'), repository: { full_name: 'a/b' } }), undefined)
  assert.equal(mapNotification({ ...node('1'), subject: { type: 'PullRequest', url: 'https://x/pulls/abc' } })?.number, undefined)
})

function fakeFetch(pages: unknown[], headersFor: (index: number) => Record<string, string> = () => ({})) {
  const calls: { url: string; method: string; body: string | undefined }[] = []
  const fetchFn: typeof fetch = async (input, init) => {
    const index = calls.length
    calls.push({ url: String(input), method: String(init?.method), body: init?.body as string | undefined })
    return new Response(JSON.stringify(pages[index] ?? []), { status: 200, headers: headersFor(index) })
  }
  const client = createRestClient({ baseUrl: 'https://api.example.ghe.com', getToken: async () => 'secret', fetchFn, now: () => NOW.getTime() })
  return { client, calls }
}

test('the inbox is requested as github.com shows it: read and unread, not done', async () => {
  const { client, calls } = fakeFetch([[node('1')]])
  const found = await fetchNotifications(client)
  assert.equal(found.length, 1)
  assert.equal(calls[0]?.url, 'https://api.example.ghe.com/notifications?all=true&is_done=false&per_page=50')
})

test('read ones are part of the inbox', async () => {
  const { client } = fakeFetch([[node('1', { unread: false }), node('2', { unread: true })]])
  assert.deepEqual((await fetchNotifications(client)).map((item) => item.unread), [false, true])
})

test('pages are followed through the Link header, up to six', async () => {
  const link = (index: number) => ({ link: `<https://api.example.ghe.com/notifications?page=${index + 2}>; rel="next", <https://api.example.ghe.com/notifications?page=9>; rel="last"` })
  const { client, calls } = fakeFetch([[node('1')], [node('2')], [node('3')], [node('4')], [node('5')], [node('6')], [node('7')]], link)
  const found = await fetchNotifications(client)
  assert.equal(found.length, 6)
  assert.equal(calls.length, 6)
  assert.equal(calls[1]?.url, 'https://api.example.ghe.com/notifications?page=2')
})

test('read is PATCH, done is DELETE, all read is PUT with a timestamp', async () => {
  const { client, calls } = fakeFetch([{}, {}, {}])
  await markNotificationRead(client, '77')
  await markNotificationDone(client, '77')
  await markAllNotificationsRead(client, NOW)
  assert.deepEqual(calls.map((call) => [call.method, call.url]), [
    ['PATCH', 'https://api.example.ghe.com/notifications/threads/77'],
    ['DELETE', 'https://api.example.ghe.com/notifications/threads/77'],
    ['PUT', 'https://api.example.ghe.com/notifications'],
  ])
  assert.deepEqual(JSON.parse(calls[2]?.body ?? ''), { last_read_at: '2026-11-18T10:00:00.000Z' })
})

async function failWith(status: number, body = '', headers: Record<string, string> = {}, token: string | null = 'secret'): Promise<unknown> {
  const fetchFn: typeof fetch = async () => new Response(body, { status, headers })
  const client = createRestClient({ baseUrl: 'https://api.example.ghe.com', getToken: async () => token ?? undefined, fetchFn, now: () => NOW.getTime() })
  return client.get('https://api.example.ghe.com/notifications').catch((error: unknown) => error)
}

test('REST failures map to the same errors as GraphQL ones', async () => {
  assert.ok((await failWith(401)) instanceof AuthError)
  assert.ok((await failWith(200, '', {}, null)) instanceof AuthError)
  assert.ok((await failWith(403, JSON.stringify({ message: 'Resource protected by organization SAML enforcement.' }))) instanceof SamlError)
  assert.ok((await failWith(403, '{}', { 'x-github-sso': 'required; url=https://example.test/sso' })) instanceof SamlError)
  assert.ok((await failWith(403, '{}')) instanceof GitHubError)
  assert.ok((await failWith(429, '{}', { 'retry-after': '30' })) instanceof RateLimitError)
  assert.ok((await failWith(403, '{}', { 'x-ratelimit-remaining': '0', 'x-ratelimit-reset': String(NOW.getTime() / 1000 + 90) })) instanceof RateLimitError)
  assert.ok((await failWith(502)) instanceof NetworkError)
  assert.ok((await failWith(404)) instanceof GitHubError)
})

test('a network failure is a NetworkError', async () => {
  const client = createRestClient({ baseUrl: 'x', getToken: async () => 't', fetchFn: async () => Promise.reject(new Error('offline')) })
  await assert.rejects(client.get('https://x/notifications'), NetworkError)
})

const inbox = [
  note({ id: 'a', repo: 'lumen-labs/copper-ui', updatedAt: hoursAgo(10), reason: 'assign', unread: false }),
  note({ id: 'b', repo: 'lumen-labs/harbor-api', updatedAt: hoursAgo(1), reason: 'mention', subjectType: 'Issue' }),
  note({ id: 'c', repo: 'lumen-labs/copper-ui', updatedAt: hoursAgo(2), reason: 'review_requested' }),
  note({ id: 'd', repo: 'lumen-labs/pixel-forge', updatedAt: hoursAgo(80), reason: 'ci_activity', subjectType: 'CheckSuite', number: undefined, unread: false }),
]

test('by repository: the most recently active repository first, newest notification first', () => {
  const groups = groupNotifications(inbox, 'repository', NOW)
  assert.deepEqual(groups.map((group) => [group.label, group.notifications.map((item) => item.id)]), [
    ['harbor-api', ['b']],
    ['copper-ui', ['c', 'a']],
    ['pixel-forge', ['d']],
  ])
})

test('repositories with the same short name keep their owner', () => {
  const groups = groupNotifications([note({ id: 'a', repo: 'lumen-labs/app' }), note({ id: 'b', repo: 'other/app' })], 'repository', NOW)
  assert.deepEqual(groups.map((group) => group.label).sort(), ['lumen-labs/app', 'other/app'])
})

test('by date: buckets in order, empty ones left out', () => {
  const groups = groupNotifications(inbox, 'date', NOW)
  assert.deepEqual(groups.map((group) => [group.label, group.notifications.map((item) => item.id)]), [
    ['Today', ['b', 'c', 'a']],
    ['Earlier this week', ['d']],
  ])
  const old = groupNotifications([note({ id: 'x', updatedAt: hoursAgo(24 * 40) }), note({ id: 'y', updatedAt: hoursAgo(24 * 14) })], 'date', NOW)
  assert.deepEqual(old.map((group) => group.label), ['Earlier this month', 'Older'])
})

test('without grouping there are no groups', () => {
  assert.deepEqual(groupNotifications(inbox, 'none', NOW), [])
})

test('reasons read as plain words', () => {
  assert.equal(reasonText('review_requested'), 'review requested')
  assert.equal(reasonText('ci_activity'), 'CI activity')
  assert.equal(reasonText('some_new_reason'), 'some new reason')
  assert.equal(reasonText(''), 'notification')
})

test('icon follows the subject, colour follows unread', () => {
  assert.deepEqual(notificationIcon(note()), { id: 'git-pull-request', color: 'charts.blue' })
  assert.deepEqual(notificationIcon(note({ subjectType: 'Issue', unread: false })), { id: 'issue-opened', color: 'disabledForeground' })
  assert.deepEqual(notificationIcon(note({ subjectType: 'CheckSuite' })).id, 'play-circle')
  assert.deepEqual(notificationIcon(note({ subjectType: 'Mystery' })).id, 'bell')
})

test('label carries the number, description the reason and age, and the repository when asked', () => {
  assert.equal(notificationLabel(note()), '#7 Fix the focus ring')
  assert.equal(notificationLabel(note({ number: undefined, title: 'Build failed on main' })), 'Build failed on main')
  assert.equal(notificationDescription(note({ updatedAt: hoursAgo(3) }), NOW), 'mentioned you · 3h')
  assert.equal(notificationDescription(note({ updatedAt: hoursAgo(3) }), NOW, 'copper-ui'), 'copper-ui · mentioned you · 3h')
})

test('tooltip', () => {
  const tip = notificationTooltip(note())
  assert.match(tip, /Fix the focus ring/)
  assert.match(tip, /Pull request #7 · lumen-labs\/copper-ui/)
  assert.match(tip, /Reason: mentioned you/)
  assert.match(tip, /Unread/)
})

test('saved view state is read defensively', () => {
  assert.deepEqual(normalizeView(undefined), DEFAULT_VIEW)
  assert.deepEqual(normalizeView('junk'), DEFAULT_VIEW)
  assert.deepEqual(normalizeView({ unreadOnly: 'yes', reasons: ['assign', 4, '', 'assign'], groupBy: 'sideways' }), { ...DEFAULT_VIEW, reasons: ['assign'] })
  assert.equal(normalizeView({ groupBy: 'date' }).groupBy, 'date')
})

test('filters: any value within a kind, all kinds together', () => {
  const ids = (view: Partial<typeof DEFAULT_VIEW>) => filterNotifications(inbox, { ...DEFAULT_VIEW, ...view }).map((item) => item.id).sort()
  assert.deepEqual(ids({}), ['a', 'b', 'c', 'd'])
  assert.deepEqual(ids({ unreadOnly: true }), ['b', 'c'])
  assert.deepEqual(ids({ reasons: ['assign', 'mention'] }), ['a', 'b'])
  assert.deepEqual(ids({ types: ['Issue', 'CheckSuite'] }), ['b', 'd'])
  assert.deepEqual(ids({ repos: ['lumen-labs/copper-ui'] }), ['a', 'c'])
  assert.deepEqual(ids({ repos: ['lumen-labs/copper-ui'], unreadOnly: true, reasons: ['review_requested'] }), ['c'])
  assert.deepEqual(ids({ reasons: ['security_alert'] }), [])
})

test('the header line describes the active filters, and only those', () => {
  assert.equal(describeView(DEFAULT_VIEW), undefined)
  assert.equal(describeView({ ...DEFAULT_VIEW, groupBy: 'date' }), undefined)
  assert.equal(isFiltering({ ...DEFAULT_VIEW, groupBy: 'date' }), false)
  assert.equal(describeView({ ...DEFAULT_VIEW, unreadOnly: true }), 'Unread')
  assert.equal(describeView({ ...DEFAULT_VIEW, unreadOnly: true, reasons: ['assign', 'mention'] }), 'Unread · assigned to you, mentioned you')
  assert.equal(describeView({ ...DEFAULT_VIEW, reasons: ['assign', 'mention', 'comment'], repos: ['lumen-labs/copper-ui'], types: ['Issue'] }), '3 reasons · Issue · copper-ui')
  assert.equal(isFiltering({ ...DEFAULT_VIEW, repos: ['a/b'] }), true)
})

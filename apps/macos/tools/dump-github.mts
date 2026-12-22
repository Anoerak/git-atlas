// node dump-github.mts
// What the PR Overview extension's own code computes on the invented board data: mapped pull requests and notifications, the
// search queries, the sections, the attention counts, the filters and the small helpers, as JSON on stdout. The Swift tests run
// it and compare. PR_OVERVIEW_EXTENSION points at the extension folder (default: the pr-overview folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { board, details, edgeNotifications, notifications, NOW } from './github-board.mts'

const extension = process.env.PR_OVERVIEW_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/pr-overview')
const load = (file: string) => import(pathToFileURL(join(extension, 'src/core', file)).href)

const { mapSearchNode } = await load('github/pull-request-mapper.ts')
const { buildSearchJobs } = await load('github/search-queries.ts')
const { mapNotification } = await load('github/notifications.ts')
const { graphqlEndpoint, restEndpoint, normalizeHost } = await load('github/endpoints.ts')
const { groupPullRequests, summarizeCounts } = await load('model/grouping.ts')
const { summarizeAttention } = await load('model/attention.ts')
const { matchesPrView } = await load('model/pr-view.ts')
const { filterNotifications, DEFAULT_VIEW } = await load('model/notification-view.ts')
const { newestFirst } = await load('model/notification-groups.ts')
const { prState } = await load('format/pr-state.ts')
const { formatAge } = await load('format/age.ts')
const { parseRemoteUrl } = await load('repos/remote-parser.ts')
const { matchesRepoPattern } = await load('repos/repo-pattern.ts')
const { repoLabels } = await load('model/repo-label.ts')

const now = new Date(NOW)
const mapAll = (nodes: unknown[]) => nodes.map(mapSearchNode).filter((pr) => pr !== undefined)
const mine = [...mapAll(board.mine), ...mapAll(board.edge.mine)]
const review = [...mapAll(board.review), ...mapAll(board.edge.review)]

const urls = (prs: { url: string }[]) => prs.map((pr) => pr.url)
const projection = (sections: Record<string, { prs: { url: string }[]; repos: { repo: string; label: string; prs: { url: string }[] }[] }>) =>
  Object.fromEntries(Object.entries(sections).map(([id, s]) => [id, { urls: urls(s.prs), groups: s.repos.map((g) => ({ repo: g.repo, label: g.label, urls: urls(g.prs) })) }]))

const allNotifications = [...notifications, ...edgeNotifications].map(mapNotification).filter(Boolean)

const groupings = [{ staleDays: 30, ignoreBots: false }, { staleDays: 30, ignoreBots: true }, { staleDays: 3, ignoreBots: false }].map((options) => {
  const sections = groupPullRequests({ mine, review }, { ...options, now })
  return { options, sections: projection(sections), counts: summarizeCounts(sections), attention: summarizeAttention(sections, allNotifications), attentionNoNotifications: summarizeAttention(sections, []), attentionUndefined: summarizeAttention(undefined, allNotifications) }
})

const allPrs = [...mine, ...review]
const prViews = [
  { attentionOnly: true, checks: [], reviews: [], repos: [], authors: [] },
  { attentionOnly: false, checks: ['failure', 'pending'], reviews: [], repos: [], authors: [] },
  { attentionOnly: false, checks: [], reviews: ['approved', 'required'], repos: ['lumen-labs/harbor-api'], authors: [] },
  { attentionOnly: false, checks: ['success'], reviews: [], repos: [], authors: ['devon-t', 'tomas-r'] },
  { attentionOnly: false, checks: [], reviews: [], repos: [], authors: [] },
].map((view) => ({ view, urls: urls(allPrs.filter((pr) => matchesPrView(pr, view))) }))

const notificationViews = [
  { unreadOnly: true, reasons: [], types: [], repos: [] },
  { unreadOnly: false, reasons: ['review_requested', 'mention'], types: [], repos: [] },
  { unreadOnly: false, reasons: [], types: ['Issue', 'Release'], repos: ['lumen-labs/harbor-api'] },
  { unreadOnly: false, reasons: [], types: [], repos: [] },
].map((view) => ({ view, ids: filterNotifications(allNotifications, { ...DEFAULT_VIEW, ...view }).sort(newestFirst).map((n: { id: string }) => n.id) }))

const remoteUrls = ['git@github.com:lumen-labs/harbor-api.git', 'https://github.com/lumen-labs/harbor-api', 'https://www.github.com/lumen-labs/harbor-api.git/', 'ssh://git@ssh.github.com:443/lumen-labs/harbor-api.git', 'git@acme.ghe.com:team/tool.git', 'https://git.example.org/a/b', 'C:/repo/thing', '/Users/me/repo', 'harbor:api']
const patterns: [string, string][] = [['lumen-labs/harbor-api', 'lumen-labs/*'], ['lumen-labs/harbor-api', 'other/*'], ['lumen-labs/harbor-api', '*/harbor-api'], ['lumen-labs/harbor-api', 'LUMEN-LABS/Harbor-API'], ['a/b/c', 'a/*'], ['a.b/c', 'a.b/*']]
const labelSets = [['a/api', 'b/api', 'a/ui'], ['x/one'], ['A/Repo', 'b/repo']]
const ageTimestamps = [NOW, '2026-12-16T08:59:40Z', '2026-12-16T08:30:00Z', '2026-12-16T03:00:00Z', '2026-12-14T09:00:00Z', '2026-12-17T09:00:00Z', 'nonsense']

process.stdout.write(JSON.stringify({
  input: { mine: [...board.mine, ...board.edge.mine], review: [...board.review, ...board.edge.review], notifications: [...notifications, ...edgeNotifications], details },
  prs: { mine, review },
  notifications: allNotifications,
  states: allPrs.map((pr) => ({ url: pr.url, state: prState(pr) })),
  jobs: [{ repos: [], orgs: [] }, { repos: ['a/1', 'a/2', 'a/3', 'a/4', 'a/5', 'a/6'], orgs: ['acme', 'beta'] }].map((scope) => ({ scope, jobs: buildSearchJobs(scope) })),
  groupings, prViews, notificationViews,
  endpoints: ['github.com', ' HTTPS://Acme.GHE.com/path ', 'acme.ghe.com', 'git.corp.example', ''].map((host) => ({ host, normalized: normalizeHost(host), graphql: graphqlEndpoint(normalizeHost(host) || 'github.com'), rest: restEndpoint(normalizeHost(host) || 'github.com') })),
  remotes: remoteUrls.map((url) => ({ url, ref: parseRemoteUrl(url) ?? null })),
  patterns: patterns.map(([slug, pattern]) => ({ slug, pattern, matches: matchesRepoPattern(slug, pattern) })),
  labels: labelSets.map((repos) => ({ repos, labels: Object.fromEntries(repoLabels(repos)) })),
  ages: ageTimestamps.map((timestamp) => ({ timestamp, age: formatAge(timestamp, now) })),
}))

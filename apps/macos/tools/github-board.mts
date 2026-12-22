// Invented GitHub data for the macOS app: the pull requests, checks and inbox of the approved boards, in the shapes the
// GitHub API sends. The mock server serves it and the parity dump feeds it to the PR Overview extension's own code.
// Nothing here is real: lumen-labs, its repositories and its people do not exist.
export const ME = 'mira-k'
export const NOW = '2026-12-16T09:00:00Z'
const OWNER = 'lumen-labs'
const agoSeconds = (seconds: number): string => new Date(Date.parse(NOW) - seconds * 1000).toISOString().replace('.000Z', 'Z')
const ago = (minutes: number): string => agoSeconds(minutes * 60)
const pageUrl = (repo: string, n: number): string => `https://github.com/${OWNER}/${repo}/pull/${n}`

type Counts = [string, number][]
interface Spec {
  n: number; repo: string; title: string; branch: string; who: string; bot?: boolean; min: number; created?: number
  draft?: boolean; decision?: string | null; mergeable?: string; reviewers?: number; fork?: boolean; labels?: string[]
  runs?: Counts; statuses?: Counts; rollup?: string | null
}

export function searchNode(s: Spec): Record<string, unknown> {
  const rollup = s.rollup === null ? null : { state: s.rollup ?? 'SUCCESS', contexts: { checkRunCountsByState: (s.runs ?? []).map(([state, count]) => ({ state, count })), statusContextCountsByState: (s.statuses ?? []).map(([state, count]) => ({ state, count })) } }
  return {
    __typename: 'PullRequest', number: s.n, title: s.title, url: pageUrl(s.repo, s.n), isDraft: s.draft === true,
    createdAt: ago(s.created ?? s.min + 120), updatedAt: ago(s.min), reviewDecision: s.decision ?? null, headRefName: s.branch,
    mergeable: s.mergeable ?? 'MERGEABLE', isCrossRepository: s.fork === true,
    author: { __typename: s.bot ? 'Bot' : 'User', login: s.who }, labels: { nodes: (s.labels ?? []).map((name) => ({ name })) },
    repository: { nameWithOwner: `${OWNER}/${s.repo}` }, reviewRequests: { totalCount: s.reviewers ?? 0 },
    commits: { nodes: [{ commit: { statusCheckRollup: rollup } }] },
  }
}

const mine: Spec[] = [
  { n: 421, repo: 'harbor-api', title: 'Add sliding-window rate limiter with per-key quotas', branch: 'feature/rate-limiter', who: ME, min: 120, decision: 'REVIEW_REQUIRED', reviewers: 2, rollup: 'PENDING', runs: [['SUCCESS', 2], ['IN_PROGRESS', 1], ['QUEUED', 2]], labels: ['api'] },
  { n: 409, repo: 'harbor-api', title: 'Cache the pricing lookup per tenant', branch: 'perf/pricing-cache', who: ME, min: 2880, decision: 'APPROVED', runs: [['SUCCESS', 5]] },
  { n: 88, repo: 'pixel-forge', title: 'Replace the sprite packer with a streaming one', branch: 'feature/stream-packer', who: ME, min: 300, decision: 'CHANGES_REQUESTED', rollup: 'FAILURE', runs: [['SUCCESS', 3], ['FAILURE', 1]] },
  { n: 415, repo: 'harbor-api', title: 'Document webhook retry policy', branch: 'docs/webhook-retries', who: ME, min: 4320, draft: true, rollup: null },
]
const review: Spec[] = [
  { n: 231, repo: 'copper-ui', title: 'Fix the focus ring on the date picker', branch: 'fix/date-picker-focus', who: 'devon-t', min: 21, decision: 'REVIEW_REQUIRED', reviewers: 1, runs: [['SUCCESS', 4]] },
  { n: 229, repo: 'copper-ui', title: 'Add a compact density to the data table', branch: 'feature/table-density', who: 'tomas-r', min: 60, decision: 'REVIEW_REQUIRED', reviewers: 1, runs: [['SUCCESS', 4]] },
  { n: 426, repo: 'harbor-api', title: 'Revoke refresh tokens on password reset', branch: 'fix/refresh-revoke', who: 'priya-n', min: 180, decision: 'REVIEW_REQUIRED', reviewers: 1, rollup: 'FAILURE', runs: [['SUCCESS', 4], ['FAILURE', 1]] },
]

// Cases the board does not show but the mapper and the grouping must handle.
const edge: { mine: Spec[]; review: Spec[] } = {
  mine: [
    { n: 77, repo: 'meadow-cli', title: 'Port the init command', branch: 'feature/init', who: ME, min: 60 * 24 * 40, rollup: 'SUCCESS', runs: [['SUCCESS', 2], ['NEUTRAL', 1], ['SKIPPED', 1]] },
    { n: 94, repo: 'meadow-cli', title: 'Rename the config keys', branch: 'chore/config-keys', who: ME, min: 50, mergeable: 'CONFLICTING', runs: [['SUCCESS', 2]] },
    { n: 93, repo: 'meadow-cli', title: 'Resolve the lockfile merge', branch: 'fix/lockfile', who: ME, min: 30, mergeable: 'CONFLICTING', fork: true, rollup: 'ERROR', runs: [['TIMED_OUT', 1], ['CANCELLED', 1]], statuses: [['ERROR', 1], ['PENDING', 2]] },
  ],
  review: [
    { n: 5, repo: 'copper-ui', title: 'Bump the lint rules', branch: 'dependabot/lint', who: 'dependabot', bot: true, min: 45, decision: 'REVIEW_REQUIRED', reviewers: 1, runs: [['SUCCESS', 3]] },
    { n: 421, repo: 'harbor-api', title: 'Add sliding-window rate limiter with per-key quotas', branch: 'feature/rate-limiter', who: ME, min: 120, reviewers: 1 },
    { n: 12, repo: 'harbor-api', title: 'A draft someone should not see', branch: 'wip', who: 'devon-t', min: 10, draft: true },
  ],
}

export const board = {
  user: { login: ME, name: 'Mira Kovac' },
  mine: mine.map(searchNode),
  review: review.map(searchNode),
  edge: { mine: edge.mine.map(searchNode), review: [...edge.review.map(searchNode), { __typename: 'Issue', number: 3 }, { __typename: 'PullRequest', number: 4 }, null] },
}

const subjectUrl = (repo: string, kind: string, n: number | null): string => `https://api.github.com/repos/${OWNER}/${repo}/${kind}${n === null ? '' : `/${n}`}`
function thread(id: string, unread: boolean, reason: string, min: number, repo: string, type: string, kind: string, n: number | null, title: string): Record<string, unknown> {
  return { id, unread, reason, updated_at: ago(min), subject: { title, url: n === null ? null : subjectUrl(repo, kind, n), type }, repository: { full_name: `${OWNER}/${repo}`, html_url: `https://github.com/${OWNER}/${repo}` } }
}

export const notifications = [
  thread('1001', true, 'review_requested', 21, 'copper-ui', 'PullRequest', 'pulls', 231, 'Fix the focus ring on the date picker'),
  thread('1002', true, 'ci_activity', 300, 'pixel-forge', 'CheckSuite', 'check-suites', 9001, 'CI failed on feature/stream-packer'),
  thread('1003', true, 'mention', 190, 'harbor-api', 'Issue', 'issues', 41, 'Retry budget is ignored for bulk exports'),
  thread('1004', true, 'state_change', 12, 'harbor-api', 'PullRequest', 'pulls', 418, 'Add device authorization endpoint (RFC 8628)'),
  thread('1005', false, 'assign', 1500, 'copper-ui', 'PullRequest', 'pulls', 226, 'Rename the density tokens'),
  thread('1006', false, 'subscribed', 4320, 'harbor-api', 'Release', 'releases', 77, 'Release v2.8.0-rc.1'),
  thread('1007', false, 'subscribed', 5760, 'pixel-forge', 'Issue', 'issues', 37, 'Sprite sheets larger than 8k fail to pack'),
]
export const edgeNotifications: unknown[] = [
  thread('1008', true, 'team_mention', 5, 'harbor-api', 'Discussion', 'discussions', null, 'Roadmap for Q1'),
  thread('1009', true, 'security_alert', 90, 'harbor-api', 'Commit', 'commits', null, 'Vulnerable dependency'),
  { id: '1010', unread: true },
  null,
]

// What the inspector fetches for one pull request, keyed by "repo#number" (repository name without the owner).
// Start and end are seconds before NOW.
const run = (name: string, status: string, conclusion: string | null, start: number | null, end: number | null) => ({ __typename: 'CheckRun', name, status, conclusion, startedAt: start === null ? null : agoSeconds(start), completedAt: end === null ? null : agoSeconds(end) })
// A changed file as GraphQL returns it: the path, the lines, and how the pull request changed it.
const file = (path: string, additions: number, deletions: number, changeType = 'MODIFIED') => ({ path, additions, deletions, changeType })
const files = (...nodes: ReturnType<typeof file>[]) => ({ nodes, pageInfo: { hasNextPage: false, endCursor: null } })
function detail(s: Spec, extra: Record<string, unknown>): Record<string, unknown> {
  const node = searchNode(s)
  return { ...node, state: 'OPEN', baseRefName: 'main', additions: 0, deletions: 0, changedFiles: 0, ...extra }
}
export const details: Record<string, Record<string, unknown>> = {
  'harbor-api#421': detail(mine[0]!, {
    additions: 412, deletions: 38, changedFiles: 14,
    files: files(
      file('src/rate-limit/limiter.ts', 52, 14), file('src/rate-limit/redis-store.ts', 90, 0, 'ADDED'), file('src/rate-limit/sliding-window.ts', 38, 0, 'ADDED'),
      file('src/rate-limit/index.ts', 6, 0, 'ADDED'), file('src/middleware/rate-limit-headers.ts', 27, 0, 'ADDED'), file('src/middleware/auth.ts', 9, 6),
      file('src/config.ts', 7, 2), file('src/routes/token.ts', 14, 9), file('src/routes/device.ts', 5, 3),
      file('test/rate-limit/limiter.test.ts', 84, 0, 'ADDED'), file('test/rate-limit/redis-store.test.ts', 41, 0, 'ADDED'),
      file('docs/rate-limiting.md', 33, 0, 'ADDED'), file('scripts/seed-quotas.ts', 4, 4, 'RENAMED'), file('package.json', 2, 0),
    ),
    reviewRequests: { nodes: [{ requestedReviewer: { __typename: 'User', login: 'priya-n', name: 'Priya N.' } }, { requestedReviewer: { __typename: 'User', login: 'devon-t', name: 'Devon T.' } }] },
    commits: { nodes: [{ commit: { statusCheckRollup: { contexts: { nodes: [
      run('build', 'COMPLETED', 'SUCCESS', 200, 128), run('lint', 'COMPLETED', 'SUCCESS', 200, 162), run('unit tests', 'IN_PROGRESS', null, 130, null),
      run('e2e', 'QUEUED', null, null, null), run('security scan', 'QUEUED', null, null, null),
    ] } } } }] },
  }),
  'harbor-api#418': detail({ n: 418, repo: 'harbor-api', title: 'Add device authorization endpoint (RFC 8628)', branch: 'feature/device-flow', who: 'priya-n', min: 12 }, { state: 'MERGED', additions: 220, deletions: 14, changedFiles: 9, reviewDecision: 'APPROVED', reviewRequests: { nodes: [] },
    files: files(
      file('src/auth/device-flow.ts', 70, 0, 'ADDED'), file('src/auth/device-codes.ts', 40, 0, 'ADDED'), file('src/routes/device.ts', 28, 0, 'ADDED'),
      file('src/routes/token.ts', 20, 9), file('src/config.ts', 6, 1), file('test/auth/device-flow.test.ts', 36, 0, 'ADDED'),
      file('test/auth/device-codes.test.ts', 14, 0, 'ADDED'), file('docs/device-flow.md', 4, 0, 'ADDED'), file('openapi.yaml', 2, 4),
    ) }),
  'copper-ui#231': detail(review[0]!, {
    additions: 27, deletions: 9, changedFiles: 3,
    files: files(file('src/components/DatePicker/date-picker.tsx', 18, 6), file('src/components/DatePicker/focus-ring.ts', 7, 0, 'ADDED'), file('src/components/DatePicker/date-picker.test.tsx', 2, 3)),
    reviewRequests: { nodes: [{ requestedReviewer: { __typename: 'User', login: ME, name: 'Mira Kovac' } }] },
    commits: { nodes: [{ commit: { statusCheckRollup: { contexts: { nodes: [run('build', 'COMPLETED', 'SUCCESS', 240, 170), run('lint', 'COMPLETED', 'SUCCESS', 240, 200), run('unit tests', 'COMPLETED', 'SUCCESS', 240, 100), run('visual', 'COMPLETED', 'SKIPPED', 240, 240)] } } } }] },
  }),
}

// The conversation of a pull request as the second query returns it, with the HTML GitHub would have rendered. Pictures are filled in by the server.
const person = (login: string) => ({ login, avatarUrl: '' })
const comment = (id: string, who: string, min: number, html: string, association = 'MEMBER', extra: Record<string, unknown> = {}) =>
  ({ id, bodyHTML: html, createdAt: ago(min), url: `${pageUrl('harbor-api', 421)}#${id}`, authorAssociation: association, author: person(who), ...extra })

export const conversations: Record<string, Record<string, unknown>> = {
  'harbor-api#421': {
    number: 421, title: 'Add sliding-window rate limiter with per-key quotas', url: pageUrl('harbor-api', 421), state: 'OPEN', isDraft: false,
    createdAt: ago(240), mergedAt: null, closedAt: null, headRefName: 'feature/rate-limiter', baseRefName: 'main', mergeStateStatus: 'BLOCKED',
    author: person(ME), mergedBy: null, commits: { totalCount: 9 },
    bodyHTML: '<h2>What</h2><p>Adds a <strong>sliding-window</strong> rate limiter to the token and device routes, with a quota per API key.</p>'
      + '<ul class="contains-task-list"><li class="task-list-item"><input type="checkbox" disabled checked> limiter and Redis store</li>'
      + '<li class="task-list-item"><input type="checkbox" disabled checked> headers (<code>X-RateLimit-*</code>)</li>'
      + '<li class="task-list-item"><input type="checkbox" disabled> docs for the quota table</li></ul>'
      + '<h2>How to try it</h2><pre><code>npm run dev\ncurl -i localhost:8080/token -H "x-api-key: demo"</code></pre>'
      + '<blockquote><p>Quotas are read at startup. Changing one needs a restart for now.</p></blockquote>'
      + '<p>Closes <a href="https://github.com/lumen-labs/harbor-api/issues/402">#402</a>. See also the <a href="https://example.com/design/rate-limits">design note</a>.</p>',
    labels: { nodes: [{ name: 'backend', color: '1d76db' }, { name: 'needs review', color: 'fbca04' }, { name: 'security', color: 'd93f0b' }] },
    assignees: { nodes: [{ login: ME }] },
    comments: { totalCount: 3, nodes: [
      comment('IC_1', 'priya-n', 200, '<p>Nice. Could the store be swapped for the in-memory one in tests? The e2e job is slow with Redis.</p>'),
      comment('IC_2', ME, 170, '<p>Yes, <code>createStore({ memory: true })</code> does that. I will add it to the test helper.</p>', 'OWNER'),
      comment('IC_3', 'release-bot', 60, '<p>Preview deployed to <a href="https://example.com/preview/421">preview-421</a>.</p>', 'NONE'),
    ] },
    reviews: { totalCount: 2, nodes: [
      { id: 'PRR_1', state: 'CHANGES_REQUESTED', bodyHTML: '<p>The window is keyed by IP when the key header is missing. That lets one client fill the table. Please key by a hash of the address and cap the table.</p>', submittedAt: ago(150), url: `${pageUrl('harbor-api', 421)}#PRR_1`, author: person('priya-n') },
      { id: 'PRR_2', state: 'COMMENTED', bodyHTML: '', submittedAt: ago(110), url: `${pageUrl('harbor-api', 421)}#PRR_2`, author: person('devon-t') },
    ] },
    reviewThreads: { totalCount: 2, nodes: [
      { id: 'PRT_1', isResolved: false, isOutdated: false, path: 'src/rate-limit/limiter.ts', line: 14, comments: { nodes: [
        comment('RC_1', 'priya-n', 149, '<p>Should this be <code>&gt;=</code>? At exactly the limit the next call is still allowed.</p>', 'MEMBER',
          { diffHunk: '@@ -10,6 +10,8 @@ export function limit(key: string) {\n   const now = Date.now()\n   const hits = store.count(key, now - WINDOW)\n+  if (hits > quota(key)) {\n+    return { allowed: false, retryAfter: WINDOW }\n+  }\n   store.add(key, now)' }),
        comment('RC_2', ME, 140, '<p>Good catch, changed. I added a test for the boundary.</p>', 'OWNER'),
      ] } },
      { id: 'PRT_2', isResolved: true, isOutdated: true, path: 'src/config.ts', line: null, comments: { nodes: [
        comment('RC_3', 'devon-t', 130, '<p>Nit: the default window could be named.</p>', 'MEMBER', { diffHunk: '@@ -3,3 +3,4 @@\n export const config = {\n   port: 8080,\n+  window: 60_000,\n }' }),
      ] } },
    ] },
  },
  'copper-ui#231': {
    number: 231, title: 'Fix focus ring on the date picker', url: pageUrl('copper-ui', 231), state: 'OPEN', isDraft: false, createdAt: ago(300), mergedAt: null, closedAt: null,
    headRefName: 'fix/date-picker-focus', baseRefName: 'main', mergeStateStatus: 'CLEAN', author: person('devon-t'), mergedBy: null, commits: { totalCount: 2 },
    bodyHTML: '<p>The focus ring was clipped inside the popover. It now draws outside the grid and follows the theme.</p>',
    labels: { nodes: [{ name: 'a11y', color: '0e8a16' }] }, assignees: { nodes: [] },
    comments: { totalCount: 0, nodes: [] }, reviews: { totalCount: 0, nodes: [] }, reviewThreads: { totalCount: 0, nodes: [] },
  },
}

// The files REST returns for a pull request, with the patch GitHub would send. One file has none, as GitHub does for a very large one.
const added = (lines: string[]): string => `@@ -0,0 +1,${lines.length} @@\n${lines.map((l) => `+${l}`).join('\n')}`
const restFile = (filename: string, status: string, additions: number, deletions: number, patch?: string, previous?: string) =>
  ({ filename, status, additions, deletions, changes: additions + deletions, ...(patch === undefined ? {} : { patch }), ...(previous ? { previous_filename: previous } : {}) })

export const patches: Record<string, Record<string, unknown>[]> = {
  'harbor-api#421': [
    restFile('src/rate-limit/limiter.ts', 'modified', 6, 2,
      '@@ -10,8 +10,12 @@ export function limit(key: string) {\n   const now = Date.now()\n-  const hits = store.count(key)\n+  const hits = store.count(key, now - WINDOW)\n-  if (hits > 100) return { allowed: false }\n+  if (hits >= quota(key)) {\n+    return { allowed: false, retryAfter: WINDOW }\n+  }\n   store.add(key, now)\n   return { allowed: true }\n }\n+\n+export const quota = (key: string): number => quotas.get(key) ?? DEFAULT_QUOTA'),
    restFile('src/rate-limit/redis-store.ts', 'added', 6, 0, added(['import { createClient } from "redis"', '', 'export function createStore(options: { memory?: boolean }) {', '  if (options.memory) return memoryStore()', '  return redisStore(createClient())', '}'])),
    restFile('src/rate-limit/sliding-window.ts', 'added', 4, 0, added(['export const WINDOW = 60_000', 'export const DEFAULT_QUOTA = 120', 'export const bucket = (t: number) => Math.floor(t / 1000)', ''])),
    restFile('src/rate-limit/index.ts', 'added', 2, 0, added(['export { limit, quota } from "./limiter"', 'export { createStore } from "./redis-store"'])),
    restFile('src/middleware/rate-limit-headers.ts', 'added', 3, 0, added(['export const headers = (r: Result) => ({', '  "X-RateLimit-Remaining": String(r.remaining),', '})'])),
    restFile('src/middleware/auth.ts', 'modified', 2, 1, '@@ -20,5 +20,6 @@ export function auth(req: Request) {\n   const key = req.headers["x-api-key"]\n-  if (!key) return reject(401)\n+  if (!key) return reject(401, "missing key")\n+  req.key = key\n   return next()\n }'),
    restFile('src/config.ts', 'modified', 2, 1, '@@ -3,3 +3,4 @@\n export const config = {\n-  port: 8000,\n+  port: 8080,\n+  window: 60_000,\n }'),
    restFile('src/routes/token.ts', 'modified', 3, 2, '@@ -8,6 +8,7 @@ router.post("/token", async (req, res) => {\n+  const allowed = limit(req.key)\n+  if (!allowed.allowed) return res.status(429).end()\n   const token = await issue(req.key)\n-  res.json(token)\n+  res.json({ ...token, ok: true })\n })'),
    restFile('src/routes/device.ts', 'modified', 1, 1, '@@ -4,3 +4,3 @@\n-router.post("/device", device)\n+router.post("/device", limited(device))'),
    restFile('test/rate-limit/limiter.test.ts', 'added', 3, 0, added(['test("allows up to the quota", () => {', '  expect(limit("k").allowed).toBe(true)', '})'])),
    restFile('test/rate-limit/redis-store.test.ts', 'added', 2, 0, added(['test("memory store counts", () => {})', ''])),
    restFile('docs/rate-limiting.md', 'added', 3, 0, added(['# Rate limiting', '', 'Each API key has a quota per minute.'])),
    restFile('scripts/seed-quotas.ts', 'renamed', 4, 4, '@@ -1,4 +1,4 @@\n-export const seed = []\n+export const seed: Quota[] = []', 'scripts/seed.ts'),
    restFile('package.json', 'modified', 2, 0),
  ],
  'copper-ui#231': [
    restFile('src/components/DatePicker/date-picker.tsx', 'modified', 3, 2, '@@ -40,5 +40,6 @@ export function DatePicker(props: Props) {\n-  <Grid className="clip">\n+  <Grid className="focus-visible">\n+    <FocusRing />\n   </Grid>'),
    restFile('src/components/DatePicker/focus-ring.ts', 'added', 2, 0, added(['export const ring = "2px solid var(--focus)"', ''])),
    restFile('src/components/DatePicker/date-picker.test.tsx', 'modified', 1, 1, '@@ -6,3 +6,3 @@\n-test("opens", () => {})\n+test("opens and keeps focus", () => {})'),
  ],
}

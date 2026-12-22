// Invented repository used by every artboard. Newest first, parents older than children.
export const REPO = 'harbor-api'
export const NOW = new Date('2026-12-15T18:00:00')

export const PEOPLE = {
  mira: { name: 'Mira Kovac', short: 'Mira K.', ini: 'MK', color: '#4f7fe0' },
  devon: { name: 'Devon Tran', short: 'Devon T.', ini: 'DT', color: '#c9822b' },
  priya: { name: 'Priya Nair', short: 'Priya N.', ini: 'PN', color: '#1f9d8a' },
  tomas: { name: 'Tomás Reyes', short: 'Tomás R.', ini: 'TR', color: '#a45bd0' },
}

// refs: [kind, name, both?]  kind: head | local | remote | tag | stash
export const COMMITS = [
  { id: 'r5', sha: '3f9a2c1', p: ['r4'], who: 'mira', min: 95, s: 'Expose rate-limit headers on 429 responses',
    body: 'Add X-RateLimit-Reset and Retry-After so clients can back off without guessing.\n\nThe limiter result already carries resetMs; round it up to whole seconds so the header never promises an earlier retry than the store allows.',
    refs: [['head', 'feature/rate-limiter']],
    files: ['M|src/middleware/rate-limit-headers.ts|14|3', 'M|src/rate-limit/limiter.ts|6|1', 'A|test/rate-limit/headers.test.ts|58|0', 'M|docs/api/rate-limits.md|21|4', 'M|openapi/harbor.yaml|9|0'] },
  { id: 'r4', sha: '9be7d04', p: ['rm'], who: 'mira', min: 230, s: 'Cover limiter edge cases with table-driven tests',
    body: 'Burst at the window boundary, clock skew of one tick, and keys that differ only by case.',
    refs: [['stash', 'stash@{0}']],
    files: ['M|test/rate-limit/limiter.test.ts|96|12', 'M|src/rate-limit/limiter.ts|8|5'] },
  { id: 'b1', sha: 'c20a6f8', p: ['mg'], who: 'tomas', min: 262, s: 'Pin transitive dependencies flagged by npm audit',
    body: 'Overrides for two advisories that have no upstream fix yet.',
    refs: [['remote', 'origin/chore/audit-fixes']],
    files: ['M|package-lock.json|212|188', 'M|package.json|4|4'] },
  { id: 'mg', sha: 'a71d35e', p: ['mp', 'd3'], who: 'devon', min: 301, s: 'Merge pull request #418 from lumen-labs/feature/oauth-device-flow',
    body: 'Device authorization grant (RFC 8628) for CLI and TV clients.',
    refs: [['local', 'main', true]],
    files: ['A|src/oauth/device/authorize.ts|118|0', 'A|src/oauth/device/poll.ts|142|0', 'M|src/routes/oauth.ts|21|2', 'A|test/oauth/device-flow.test.ts|203|0', 'M|openapi/harbor.yaml|64|0'] },
  { id: 'rm', sha: '5d08b92', p: ['r3', 'mp'], who: 'mira', min: 380, s: "Merge branch 'main' into feature/rate-limiter",
    body: '', refs: [],
    files: ['M|src/pagination/cursor.ts|18|7', 'A|test/pagination/boundary.test.ts|44|0'] },
  { id: 'd3', sha: 'e4c1f7a', p: ['d2'], who: 'priya', min: 452, s: 'Poll token endpoint with backoff until the user approves',
    body: 'Honour slow_down by adding five seconds to the interval, as the RFC requires.',
    refs: [['local', 'feature/oauth-device-flow', true]],
    files: ['M|src/oauth/device/poll.ts|77|9', 'M|test/oauth/device-flow.test.ts|54|6'] },
  { id: 'r3', sha: '18fa6c3', p: ['r2'], who: 'mira', min: 1560, s: 'Add sliding-window limiter with per-key quotas',
    body: '', refs: [['remote', 'origin/feature/rate-limiter']],
    files: ['A|src/rate-limit/sliding-window.ts|131|0', 'M|src/rate-limit/limiter.ts|22|6', 'A|test/rate-limit/sliding-window.test.ts|118|0'] },
  { id: 'd2', sha: 'b6903de', p: ['d1'], who: 'priya', min: 1740, s: 'Store device codes in Redis with a 10 minute TTL',
    body: '', refs: [], files: ['M|src/oauth/device/store.ts|39|4', 'M|src/config.ts|6|0'] },
  { id: 'mp', sha: '72ce1a9', p: ['m2', 'f2'], who: 'devon', min: 2010, s: 'Merge pull request #412 from lumen-labs/fix/pagination-offset',
    body: '', refs: [],
    files: ['M|src/pagination/cursor.ts|18|7', 'A|test/pagination/boundary.test.ts|44|0'] },
  { id: 'r2', sha: 'f05b48d', p: ['r1'], who: 'mira', min: 2160, s: 'Add Redis-backed token bucket',
    body: '', refs: [], files: ['A|src/rate-limit/redis-store.ts|88|0', 'M|src/config.ts|9|1'] },
  { id: 'd1', sha: '0a97e6c', p: ['m2'], who: 'priya', min: 3000, s: 'Add device authorization endpoint (RFC 8628)',
    body: '', refs: [], files: ['A|src/oauth/device/authorize.ts|118|0', 'M|src/routes/oauth.ts|21|2'] },
  { id: 'f2', sha: '8d3c5b2', p: ['f1'], who: 'tomas', min: 3200, s: 'Fix off-by-one when the cursor lands on a page boundary',
    body: '', refs: [['local', 'fix/pagination-offset']],
    files: ['M|src/pagination/cursor.ts|18|7', 'M|test/pagination/boundary.test.ts|12|3'] },
  { id: 'r1', sha: 'c4e2907', p: ['m2'], who: 'mira', min: 3480, s: 'Add rate-limit middleware skeleton',
    body: '', refs: [], files: ['A|src/middleware/rate-limit.ts|42|0', 'M|src/app.ts|3|0', 'A|src/rate-limit/limiter.ts|54|0'] },
  { id: 'm2', sha: '61fb0a4', p: ['mh'], who: 'devon', min: 4320, s: 'Release 2.8.0-rc.1',
    body: '', refs: [['tag', 'v2.8.0-rc.1']], files: ['M|package.json|1|1', 'M|CHANGELOG.md|38|0'] },
  { id: 'f1', sha: 'ad58213', p: ['m1'], who: 'tomas', min: 4800, s: 'Reproduce pagination offset bug in integration test',
    body: '', refs: [], files: ['A|test/pagination/boundary.test.ts|44|0'] },
  { id: 'mh', sha: '2e9f7c0', p: ['m1', 'h1'], who: 'devon', min: 5400, s: "Merge branch 'release/2.7' into main",
    body: '', refs: [], files: ['M|src/auth/refresh.ts|14|2', 'M|CHANGELOG.md|6|0'] },
  { id: 'h1', sha: 'd7a4b65', p: ['c0'], who: 'priya', min: 7200, s: 'Revoke refresh tokens on password reset',
    body: '', refs: [['tag', 'v2.7.3'], ['local', 'release/2.7', true]],
    files: ['M|src/auth/refresh.ts|14|2', 'A|test/auth/password-reset.test.ts|61|0'] },
  { id: 'm1', sha: '49c0e8f', p: ['c2'], who: 'tomas', min: 8640, s: 'Bump openapi-generator to 7.9.0 (#409)',
    body: '', refs: [], files: ['M|package.json|3|3', 'M|package-lock.json|140|129', 'M|openapi/generator.json|5|5'] },
  { id: 'c2', sha: 'fb12d93', p: ['c1'], who: 'devon', min: 14000, s: 'Switch CI to Node 24',
    body: '', refs: [], files: ['M|.github/workflows/ci.yml|6|6', 'M|.nvmrc|1|1'] },
  { id: 'c1', sha: '07e5a4c', p: ['c0'], who: 'mira', min: 20000, s: 'Add ETag support to collection endpoints',
    body: '', refs: [], files: ['M|src/routes/collections.ts|33|4', 'A|src/http/etag.ts|47|0', 'M|test/collections.test.ts|29|2'] },
  { id: 'c0', sha: 'e83b61d', p: ['x1'], who: 'devon', min: 50400, s: 'Release 2.7.2',
    body: '', refs: [['tag', 'v2.7.2']], files: ['M|package.json|1|1', 'M|CHANGELOG.md|12|0'] },
  { id: 'x1', sha: '95d2c07', p: ['x2'], who: 'priya', min: 57600, s: 'Document webhook retry policy',
    body: '', refs: [], files: ['M|docs/webhooks.md|40|8'] },
  { id: 'x2', sha: '3ab8f41', p: [], who: 'tomas', min: 63000, s: 'Add CODEOWNERS',
    body: '', refs: [], files: ['A|.github/CODEOWNERS|14|0'] },
]

export const WIP = {
  staged: [['M', 'src/middleware/rate-limit-headers.ts', 12, 3], ['A', 'test/rate-limit/retry-after.test.ts', 64, 0]],
  changed: [['M', 'src/rate-limit/redis-store.ts', 9, 2], ['M', 'src/config.ts', 4, 0], ['D', 'docs/rate-limit-draft.md', 0, 31]],
  untracked: [['U', 'scripts/seed-quotas.ts', 38, 0]],
}

const plural = (n, unit) => `${n} ${unit}${n === 1 ? '' : 's'} ago`
export function ago(min) {
  if (min < 60) return plural(min, 'minute')
  if (min < 1440) return plural(Math.round(min / 60), 'hour')
  if (min < 10080) return plural(Math.round(min / 1440), 'day')
  if (min < 43200) return plural(Math.round(min / 10080), 'week')
  return plural(Math.round(min / 43200), 'month')
}

export function agoShort(min) {
  if (min < 60) return `${min}m ago`
  if (min < 1440) return `${Math.round(min / 60)}h ago`
  if (min < 10080) return `${Math.round(min / 1440)}d ago`
  if (min < 43200) return `${Math.round(min / 10080)}w ago`
  return `${Math.round(min / 43200)}mo ago`
}

export function absolute(min) {
  const d = new Date(NOW.getTime() - min * 60000)
  const day = d.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' })
  const time = d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
  return `${day}, ${time}`
}

export function fileObj(spec) {
  const [st, path, add, del] = spec.split('|')
  const cut = path.lastIndexOf('/')
  return { st, name: path.slice(cut + 1), dir: cut < 0 ? '' : path.slice(0, cut + 1), path, add: +add, del: +del }
}

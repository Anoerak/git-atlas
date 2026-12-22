// Invented pull requests, checks, inbox and one conversation for the boards 32 to 40.
// Same repository, people and clock as the graph boards (data.mjs), so the numbers agree with Compare and the merge preview.
export const OWNER = 'lumen-labs'

// state: draft | waiting | changes | approved | open     ci: failing | running | passing | none
// sec: review (waiting for my review) | mine | drafts
export const PRS = [
  { n: 421, repo: 'harbor-api', title: 'Add sliding-window rate limiter with per-key quotas', branch: 'feature/rate-limiter', who: 'mira', state: 'waiting', ci: 'running', ciText: '3 of 5 running', conflict: true, review: 'Waiting for Priya N., Devon T.', min: 120, sec: 'mine', files: 12, add: 723, del: 5 },
  { n: 88, repo: 'pixel-forge', title: 'Replace the sprite packer with a streaming one', branch: 'feature/stream-packer', who: 'mira', state: 'changes', ci: 'failing', ciText: '1 of 4 failed', review: 'Changes requested by Tomás R.', min: 300, sec: 'mine', files: 9, add: 266, del: 301 },
  { n: 422, repo: 'harbor-api', title: 'Cache the pricing lookup per tenant', branch: 'perf/pricing-cache', who: 'mira', state: 'approved', ci: 'passing', ciText: '5 of 5 passed', review: 'Approved by Devon T.', min: 2880, sec: 'mine', files: 6, add: 121, del: 44 },
  { n: 231, repo: 'copper-ui', title: 'Fix the focus ring on the date picker', branch: 'fix/date-picker-focus', who: 'devon', state: 'waiting', ci: 'passing', ciText: '4 of 4 passed', review: 'Review requested from you', min: 21, sec: 'review', files: 3, add: 27, del: 9 },
  { n: 229, repo: 'copper-ui', title: 'Add a compact density to the data table', branch: 'feature/table-density', who: 'tomas', state: 'waiting', ci: 'passing', ciText: '4 of 4 passed', review: 'Review requested from you', min: 60, sec: 'review', files: 11, add: 188, del: 52 },
  { n: 426, repo: 'harbor-api', title: 'Revoke refresh tokens on password reset', branch: 'fix/refresh-revoke', who: 'priya', state: 'waiting', ci: 'failing', ciText: '1 of 5 failed', review: 'Review requested from you', min: 180, sec: 'review', files: 4, add: 61, del: 14 },
  { n: 415, repo: 'harbor-api', title: 'Document webhook retry policy', branch: 'docs/webhook-retries', who: 'mira', state: 'draft', ci: 'none', ciText: 'No checks', review: 'Draft', min: 4320, sec: 'drafts', files: 2, add: 63, del: 8 },
]
export const prByNumber = (n) => PRS.find((p) => p.n === n)
export const inSection = (sec) => PRS.filter((p) => p.sec === sec).sort((a, b) => a.min - b.min)

export const STATE_TEXT = { draft: 'Draft', waiting: 'Waiting for review', changes: 'Changes requested', approved: 'Approved', open: 'Open' }
export const STATE_SHORT = { draft: 'Draft', waiting: 'Waiting', changes: 'Changes', approved: 'Approved', open: 'Open' }

// Checks of #421. st: ok | run | queued | fail
export const CHECKS = [
  { name: 'build', st: 'ok', time: '1m 12s' },
  { name: 'lint', st: 'ok', time: '38s' },
  { name: 'unit tests', st: 'run', time: '2m 10s' },
  { name: 'e2e', st: 'queued', time: '' },
  { name: 'security scan', st: 'queued', time: '' },
]

// kind: pr | issue | ci | release
export const INBOX = [
  { id: 4, unread: true, kind: 'pr', n: 418, repo: 'harbor-api', title: 'Add device authorization endpoint (RFC 8628)', reason: 'Merged', min: 12 },
  { id: 1, unread: true, kind: 'pr', n: 231, repo: 'copper-ui', title: 'Fix the focus ring on the date picker', reason: 'Review requested', min: 21 },
  { id: 3, unread: true, kind: 'issue', n: 41, repo: 'harbor-api', title: 'Retry budget is ignored for bulk exports', reason: 'Mentioned you', min: 190 },
  { id: 2, unread: true, kind: 'ci', n: null, repo: 'pixel-forge', title: 'CI failed on feature/stream-packer', reason: 'CI activity', min: 300 },
  { id: 5, unread: false, kind: 'pr', n: 226, repo: 'copper-ui', title: 'Rename the density tokens', reason: 'Assigned to you', min: 1500 },
  { id: 6, unread: false, kind: 'release', n: null, repo: 'harbor-api', title: 'Release v2.8.0-rc.1', reason: 'Subscribed', min: 4320 },
  { id: 7, unread: false, kind: 'issue', n: 37, repo: 'pixel-forge', title: 'Sprite sheets larger than 8k fail to pack', reason: 'Subscribed', min: 5760 },
]
export const KIND_ICON = { pr: 'pr', issue: 'issue', ci: 'fail', release: 'tag' }
export const REPOS = [['harbor-api', 3], ['pixel-forge', 1], ['copper-ui', 2], ['meadow-cli', 0]]

// The conversation of #421. Read only: the boards link to GitHub to reply.
export const CONVO = {
  body: [
    ['p', 'Replaces the fixed-window counter with a sliding window, so a burst at the window boundary no longer lets through twice the quota.'],
    ['h', 'What changed'],
    ['li', '<code>SlidingWindowLimiter</code> with per-key quotas read from <code>config.rateLimit.keys</code>'],
    ['li', 'Redis token bucket as the shared store, an in-memory store for tests'],
    ['li', '<code>Retry-After</code> and <code>X-RateLimit-Reset</code> on every 429'],
  ],
  labels: [['rate-limit', '#4da3ff'], ['needs-docs-review', '#e2a53a']],
  reviewers: [['priya', 'Requested'], ['devon', 'Requested']],
  // A review thread: the diff hunk it hangs on, then its comments.
  thread: {
    file: 'src/middleware/rate-limit-headers.ts', line: 17, resolved: false,
    hunk: [['ctx', 15, '  res.setHeader(HEADER_LIMIT, String(result.limit))'], ['ctx', 16, '  res.setHeader(HEADER_REMAINING, String(result.remaining))'], ['add', 17, '  res.setHeader(HEADER_RESET, String(Math.floor(result.resetMs / 1000)))'], ['add', 18, '']],
    comments: [
      { who: 'priya', min: 70, text: 'Reset is an epoch timestamp here but Retry-After is a number of seconds. Worth a line in the docs so clients do not mix them up.' },
      { who: 'mira', min: 45, text: 'Agreed, I am adding a note to docs/api/rate-limits.md.' },
    ],
  },
  events: [
    { kind: 'commits', who: 'mira', min: 120, n: 6 },
    { kind: 'comment', who: 'devon', min: 110, text: 'Can you rebase onto main? openapi/harbor.yaml conflicts after #418.' },
    { kind: 'review', who: 'priya', min: 70 },
    { kind: 'request', who: 'mira', min: 90, names: ['devon', 'priya'] },
  ],
}

// Checks and files for the other pull requests, enough for the inspector.
export const checksOf = (p) => {
  if (p.n === 421) return CHECKS
  const base = [['build', '1m 05s'], ['lint', '31s'], ['unit tests', '2m 48s'], ['e2e', '4m 02s']]
  const failAt = p.ci === 'failing' ? 2 : -1
  return base.map(([name, time], i) => ({ name, st: i === failAt ? 'fail' : 'ok', time }))
}
export const FILES = {
  421: null,
  231: [['M', 'src/date-picker/focus-ring.css', 12, 4], ['M', 'src/date-picker/date-picker.tsx', 9, 3], ['M', 'test/date-picker.test.tsx', 6, 2]],
}

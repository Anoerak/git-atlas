// Invented pull requests, inbox and CI for the macOS boards. Same people and repo as the Git Atlas sample.
// The current user is Mira Kovac, who owns feature/rate-limiter.
export const ME = 'mira'
export const OWNER = 'lumen-labs'

export const AUTHORS = {
  mira: { name: 'Mira Kovac', login: 'mira-k', ini: 'MK', color: '#4f7fe0' },
  devon: { name: 'Devon Tran', login: 'devon-t', ini: 'DT', color: '#c9822b' },
  priya: { name: 'Priya Nair', login: 'priya-n', ini: 'PN', color: '#1f9d8a' },
  tomas: { name: 'Tomás Reyes', login: 'tomas-r', ini: 'TR', color: '#a45bd0' },
}

// state: draft | waiting | changes | approved | open     ci: failing | running | passing | none
export const PRS = [
  { n: 421, repo: 'harbor-api', title: 'Add sliding-window rate limiter with per-key quotas', branch: 'feature/rate-limiter', who: 'mira', state: 'waiting', ci: 'running', ciText: '3 of 5 running', review: 'Waiting for Priya N., Devon T.', min: 120, sec: 'mine', files: 14, add: 412, del: 38 },
  { n: 409, repo: 'harbor-api', title: 'Cache the pricing lookup per tenant', branch: 'perf/pricing-cache', who: 'mira', state: 'approved', ci: 'passing', ciText: '5 of 5 passed', review: 'Approved by Devon T.', min: 2880, sec: 'mine', files: 6, add: 121, del: 44 },
  { n: 88, repo: 'pixel-forge', title: 'Replace the sprite packer with a streaming one', branch: 'feature/stream-packer', who: 'mira', state: 'changes', ci: 'failing', ciText: '1 of 4 failed', review: 'Changes requested by Tomás R.', min: 300, sec: 'mine', files: 9, add: 266, del: 301 },
  { n: 415, repo: 'harbor-api', title: 'Document webhook retry policy', branch: 'docs/webhook-retries', who: 'mira', state: 'draft', ci: 'none', ciText: 'No checks', review: 'Draft', min: 4320, sec: 'drafts', files: 2, add: 63, del: 8 },
  { n: 231, repo: 'copper-ui', title: 'Fix the focus ring on the date picker', branch: 'fix/date-picker-focus', who: 'devon', state: 'waiting', ci: 'passing', ciText: '4 of 4 passed', review: 'Review requested from you', min: 21, sec: 'review', files: 3, add: 27, del: 9 },
  { n: 229, repo: 'copper-ui', title: 'Add a compact density to the data table', branch: 'feature/table-density', who: 'tomas', state: 'waiting', ci: 'passing', ciText: '4 of 4 passed', review: 'Review requested from you', min: 60, sec: 'review', files: 11, add: 188, del: 52 },
  { n: 426, repo: 'harbor-api', title: 'Revoke refresh tokens on password reset', branch: 'fix/refresh-revoke', who: 'priya', state: 'waiting', ci: 'failing', ciText: '1 of 5 failed', review: 'Review requested from you', min: 180, sec: 'review', files: 4, add: 61, del: 14 },
]

export const MERGED = { n: 418, repo: 'harbor-api', title: 'Add device authorization endpoint (RFC 8628)', who: 'priya', min: 12, base: 'main' }

export const CHECKS = [
  { name: 'build', st: 'ok', time: '1m 12s' },
  { name: 'lint', st: 'ok', time: '38s' },
  { name: 'unit tests', st: 'run', time: '2m 10s' },
  { name: 'e2e', st: 'queued', time: '' },
  { name: 'security scan', st: 'queued', time: '' },
]

// kind: pr | issue | ci | release
export const INBOX = [
  { id: 1, unread: true, kind: 'pr', n: 231, repo: 'copper-ui', title: 'Fix the focus ring on the date picker', reason: 'Review requested', min: 21 },
  { id: 2, unread: true, kind: 'ci', n: null, repo: 'pixel-forge', title: 'CI failed on feature/stream-packer', reason: 'CI activity', min: 300 },
  { id: 3, unread: true, kind: 'issue', n: 41, repo: 'harbor-api', title: 'Retry budget is ignored for bulk exports', reason: 'Mentioned you', min: 190 },
  { id: 4, unread: true, kind: 'pr', n: 418, repo: 'harbor-api', title: 'Add device authorization endpoint (RFC 8628)', reason: 'Merged', min: 12 },
  { id: 5, unread: false, kind: 'pr', n: 226, repo: 'copper-ui', title: 'Rename the density tokens', reason: 'Assigned to you', min: 1500 },
  { id: 6, unread: false, kind: 'release', n: null, repo: 'harbor-api', title: 'Release v2.8.0-rc.1', reason: 'Subscribed', min: 4320 },
  { id: 7, unread: false, kind: 'issue', n: 37, repo: 'pixel-forge', title: 'Sprite sheets larger than 8k fail to pack', reason: 'Subscribed', min: 5760 },
]

export const REPOS = [
  { name: 'harbor-api', prs: 3, branch: 'feature/rate-limiter', path: '~/Developer/harbor-api' },
  { name: 'pixel-forge', prs: 1, branch: 'feature/stream-packer', path: '~/Developer/pixel-forge' },
  { name: 'copper-ui', prs: 2, branch: 'main', path: '~/Developer/copper-ui' },
  { name: 'meadow-cli', prs: 0, branch: 'main', path: '~/Developer/meadow-cli' },
]

export const STATE_TEXT = { draft: 'Draft', waiting: 'Waiting for review', changes: 'Changes requested', approved: 'Approved', open: 'Open' }
export const STATE_ICON = { draft: 'pr-draft', waiting: 'clock', changes: 'changes', approved: 'approved', open: 'pr' }
export const CI_ICON = { failing: 'fail', running: 'spinner', passing: 'ok', none: 'queued' }

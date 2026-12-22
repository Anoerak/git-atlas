// The diffs of the invented pull request #421, as GitHub's files endpoint returns them (path, status, counts and a patch).
const HEADERS_PATCH = [
  '@@ -1,7 +1,21 @@',
  " import type { Request, Response, NextFunction } from 'express'",
  "-import { limiter } from '../rate-limit/limiter.ts'",
  "+import { limiter, type LimitResult } from '../rate-limit/limiter.ts'",
  " import { config } from '../config.ts'",
  ' ',
  " const HEADER_LIMIT = 'X-RateLimit-Limit'",
  " const HEADER_REMAINING = 'X-RateLimit-Remaining'",
  "+const HEADER_RESET = 'X-RateLimit-Reset'",
  "+const HEADER_RETRY_AFTER = 'Retry-After'",
  ' ',
  '+function secondsUntil(resetMs: number): number {',
  '+  return Math.ceil((resetMs - Date.now()) / 1000)',
  '+}',
  '+',
  '+function writeHeaders(res: Response, result: LimitResult): void {',
  '+  res.setHeader(HEADER_LIMIT, String(result.limit))',
  '+  res.setHeader(HEADER_REMAINING, String(result.remaining))',
  '+  res.setHeader(HEADER_RESET, String(Math.floor(result.resetMs / 1000)))',
  '+',
  '+  if (!result.allowed) {',
  '+    res.setHeader(HEADER_RETRY_AFTER, String(secondsUntil(result.resetMs)))',
  '+  }',
  '+}',
].join('\n')

// An added file: every line is new.
function added(name: string, lines: number): string {
  return [`@@ -0,0 +1,${lines} @@`, ...Array.from({ length: lines }, (_, at) => `+${at === 0 ? `// ${name}` : at % 9 === 0 ? '' : `  const step${at} = await run(${at})`}`)].join('\n')
}

interface RestFile {
  filename: string
  status: string
  additions: number
  deletions: number
  patch?: string
  previous_filename?: string
}

export const FILES_421: RestFile[] = [
  { filename: 'docs/api/rate-limits.md', status: 'modified', additions: 21, deletions: 3, patch: '@@ -10,4 +10,22 @@\n Limits apply per key.\n-Window: fixed.\n-Burst: none.\n-Reset: unspecified.\n+Window: sliding.\n+Reset: epoch seconds in X-RateLimit-Reset.' },
  { filename: 'openapi/harbor.yaml', status: 'modified', additions: 9, deletions: 0, patch: '@@ -88,3 +88,12 @@\n   responses:\n     "200":\n       description: OK\n+    "429":\n+      description: Too many requests\n+      headers:\n+        Retry-After:\n+          schema: { type: integer }' },
  { filename: 'src/config.ts', status: 'modified', additions: 15, deletions: 1, patch: '@@ -4,2 +4,16 @@\n export const config = {\n-  rateLimit: { max: 100 },\n+  rateLimit: { windowMs: 60000, keys: { default: 100, premium: 1000 } },' },
  { filename: 'src/app.ts', status: 'modified', additions: 3, deletions: 0, patch: "@@ -12,2 +12,5 @@\n app.use(json())\n+app.use(rateLimit)\n+app.use(rateLimitHeaders)" },
  { filename: 'src/middleware/rate-limit-headers.ts', status: 'modified', additions: 46, deletions: 1, patch: HEADERS_PATCH },
  { filename: 'src/middleware/rate-limit.ts', status: 'added', additions: 42, deletions: 0, patch: added('rate-limit.ts', 42) },
  { filename: 'src/rate-limit/sliding-window.ts', status: 'added', additions: 131, deletions: 0, patch: added('sliding-window.ts', 131) },
  { filename: 'src/rate-limit/limiter.ts', status: 'added', additions: 96, deletions: 0, patch: added('limiter.ts', 96) },
  { filename: 'src/rate-limit/redis-store.ts', status: 'added', additions: 88, deletions: 0, patch: added('redis-store.ts', 88) },
  { filename: 'test/rate-limit/sliding-window.test.ts', status: 'added', additions: 118, deletions: 0, patch: added('sliding-window.test.ts', 118) },
  { filename: 'test/rate-limit/limiter.test.ts', status: 'added', additions: 96, deletions: 0, patch: added('limiter.test.ts', 96) },
  { filename: 'test/rate-limit/headers.test.ts', status: 'added', additions: 58, deletions: 0, patch: added('headers.test.ts', 58) },
]

// Any other pull request of the harness: two small files, one of them without a patch, as a binary file arrives.
export const FILES_OTHER: RestFile[] = [
  { filename: 'src/index.ts', status: 'modified', additions: 2, deletions: 1, patch: '@@ -1,3 +1,4 @@\n import { start } from "./start"\n-start()\n+start({ quiet: true })\n+export {}' },
  { filename: 'assets/logo.png', status: 'modified', additions: 0, deletions: 0 },
]

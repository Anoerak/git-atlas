// Tiny TypeScript highlighter for the diff pane, enough for the mock-up.
const KW = /\b(import|from|export|async|function|const|let|return|if|else|type|new|await|as|of|interface|throw)\b/g
const CTL = new Set(['import', 'from', 'export', 'return', 'if', 'else', 'await', 'throw'])

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

export function hl(line) {
  if (!line) return ' '
  const m = line.match(/^(\s*)(\/\/.*)$/)
  if (m) return `${m[1]}<span class="m">${esc(m[2])}</span>`
  const tokens = []
  const stash = (cls, text) => `\u0001${String.fromCharCode(96 + tokens.push(`<span class="${cls}">${esc(text)}</span>`))}\u0002`
  let out = line.replace(/('[^']*'|`[^`]*`)/g, (x) => stash('s', x))
  out = out.replace(/\/\/.*$/, (x) => stash('m', x))
  out = esc(out)
  out = out.replace(KW, (w) => `<span class="${CTL.has(w) ? 'q' : 'k'}">${w}</span>`)
  out = out.replace(/\b([A-Z][A-Za-z]+)\b(?![^<]*>)/g, '<span class="y">$1</span>')
  out = out.replace(/\b([A-Z][A-Z_]{3,})\b(?![^<]*>)/g, '<span class="o">$1</span>')
  out = out.replace(/\b([a-z][A-Za-z0-9]*)(?=\()/g, '<span class="f">$1</span>')
  out = out.replace(/\.([a-z][A-Za-z0-9]*)\b(?!\()/g, '.<span class="v">$1</span>')
  out = out.replace(/\b(\d+)\b(?![^<]*>)/g, '<span class="n">$1</span>')
  return out.replace(/\u0001([a-z])\u0002/g, (_, c) => tokens[c.charCodeAt(0) - 97])
}

// [leftNo, left, rightNo, right, kind] kind: ctx | add | del | mod
const L = (a, b) => [a, b]
export const DIFF = [
  [1, "import type { Request, Response, NextFunction } from 'express'", 1, "import type { Request, Response, NextFunction } from 'express'", 'ctx'],
  [2, "import { limiter } from '../rate-limit/limiter.ts'", 2, "import { limiter, type LimitResult } from '../rate-limit/limiter.ts'", 'mod'],
  [3, "import { config } from '../config.ts'", 3, "import { config } from '../config.ts'", 'ctx'],
  [4, '', 4, '', 'ctx'],
  [5, "const HEADER_LIMIT = 'X-RateLimit-Limit'", 5, "const HEADER_LIMIT = 'X-RateLimit-Limit'", 'ctx'],
  [6, "const HEADER_REMAINING = 'X-RateLimit-Remaining'", 6, "const HEADER_REMAINING = 'X-RateLimit-Remaining'", 'ctx'],
  [null, '', 7, "const HEADER_RESET = 'X-RateLimit-Reset'", 'add'],
  [null, '', 8, "const HEADER_RETRY_AFTER = 'Retry-After'", 'add'],
  [7, '', 9, '', 'ctx'],
  [null, '', 10, 'function secondsUntil(resetMs: number): number {', 'add'],
  [null, '', 11, '  return Math.ceil((resetMs - Date.now()) / 1000)', 'add'],
  [null, '', 12, '}', 'add'],
  [null, '', 13, '', 'add'],
  [null, '', 14, 'function writeHeaders(res: Response, result: LimitResult): void {', 'add'],
  [null, '', 15, '  res.setHeader(HEADER_LIMIT, String(result.limit))', 'add'],
  [null, '', 16, '  res.setHeader(HEADER_REMAINING, String(result.remaining))', 'add'],
  [null, '', 17, '  res.setHeader(HEADER_RESET, String(Math.floor(result.resetMs / 1000)))', 'add'],
  [null, '', 18, '', 'add'],
  [null, '', 19, '  if (!result.allowed) {', 'add'],
  [null, '', 20, '    res.setHeader(HEADER_RETRY_AFTER, String(secondsUntil(result.resetMs)))', 'add'],
  [null, '', 21, '  }', 'add'],
  [null, '', 22, '}', 'add'],
  [null, '', 23, '', 'add'],
  [8, 'export async function rateLimit(req: Request, res: Response, next: NextFunction) {', 24, 'export async function rateLimit(req: Request, res: Response, next: NextFunction) {', 'ctx'],
  [9, '  const key = req.auth?.clientId ?? req.ip', 25, '  const key = req.auth?.clientId ?? req.ip', 'ctx'],
  [10, '  const result = await limiter.consume(key, config.rateLimit.points)', 26, '  const result = await limiter.consume(key, config.rateLimit.points)', 'ctx'],
  [11, '', 27, '', 'ctx'],
  [12, '  res.setHeader(HEADER_LIMIT, String(result.limit))', 28, '  writeHeaders(res, result)', 'mod'],
  [13, '  res.setHeader(HEADER_REMAINING, String(result.remaining))', null, '', 'del'],
  [14, '', 29, '', 'ctx'],
  [15, '  if (!result.allowed) {', 30, '  if (!result.allowed) {', 'ctx'],
  [16, "    res.status(429).json({ error: 'rate_limited' })", 31, "    res.status(429).json({ error: 'rate_limited', retryAfter: secondsUntil(result.resetMs) })", 'mod'],
  [17, '    return', 32, '    return', 'ctx'],
  [18, '  }', 33, '  }', 'ctx'],
  [20, '  next()', 35, '  next()', 'ctx'],
  [21, '}', 36, '}', 'ctx'],
]

export function diffRows() {
  const row = (cls, a, b, t) => `<div class="dl ${cls}"><span class="ln">${a ?? ''}</span><span class="ln">${b ?? ''}</span><span class="cl">${hl(t)}</span></div>`
  const rows = []
  for (const [ln, lt, rn, rt, kind] of DIFF) {
    if (kind === 'ctx') rows.push(row('', ln, rn, rt))
    else if (kind === 'add') rows.push(row('add', '', rn, rt))
    else if (kind === 'del') rows.push(row('del', ln, '', lt))
    else rows.push(row('del', ln, '', lt), row('add', '', rn, rt))
  }
  return rows.join('\n')
}

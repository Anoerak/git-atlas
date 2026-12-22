import type { ReflogKind } from '../model/reflog.ts'

// The new HEAD, the selector (with the time as unix seconds) and the subject git wrote.
export const REFLOG_FORMAT = '%H%x1f%gd%x1f%gs'

const FIELD = '\x1f'
const FULL_HASH = /^[0-9a-f]{40}$/
const REBASE_STEP = /^(?:rebase|pull)[^:(]*\((\w+)\)/
const CHECKOUT_MOVE = /^checkout: moving from (\S+) to (\S+)$/
const RETURNING_TO = /returning to refs\/heads\/(.+)$/

export interface RawReflogEntry {
  hash: string
  time: number
  subject: string
}

export function parseReflog(text: string): RawReflogEntry[] {
  const entries: RawReflogEntry[] = []
  for (const line of text.split('\n')) {
    const [hash, selector, subject] = line.split(FIELD)
    if (!hash || selector === undefined || subject === undefined) continue
    const time = /@\{(\d+)\}$/.exec(selector)
    entries.push({ hash, time: time ? Number(time[1]) : 0, subject })
  }
  return entries
}

// start, pick, continue, finish, abort and the like; null when the entry is not part of a rebase.
export function rebaseStep(subject: string): string | null {
  return REBASE_STEP.exec(subject)?.[1] ?? null
}

// The two sides of "checkout: moving from A to B"; a side is a full hash when HEAD was detached there.
export function checkoutMove(subject: string): { from: string; to: string } | null {
  const match = CHECKOUT_MOVE.exec(subject)
  return match ? { from: match[1]!, to: match[2]! } : null
}

export function returningTo(subject: string): string | null {
  return RETURNING_TO.exec(subject)?.[1] ?? null
}

export const isFullHash = (name: string): boolean => FULL_HASH.test(name)

export function classify(subject: string): ReflogKind {
  if (rebaseStep(subject)) return 'rebase'
  if (subject.startsWith('commit (amend)')) return 'amend'
  if (subject.startsWith('commit (merge)') || subject.startsWith('merge ')) return 'merge'
  if (subject.startsWith('commit')) return 'commit'
  if (subject.startsWith('checkout: moving from')) return 'checkout'
  if (subject.startsWith('pull')) return 'pull'
  if (subject.startsWith('reset:')) return 'reset'
  if (subject.startsWith('cherry-pick')) return 'cherry-pick'
  if (subject.startsWith('revert')) return 'revert'
  return 'other'
}

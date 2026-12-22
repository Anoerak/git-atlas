import { shortHash } from '../model/commit.ts'
import type { ReflogEntry, ReflogKind, UndoPlan } from '../model/reflog.ts'
import { entryText } from './describe.ts'
import { checkoutMove, isFullHash, rebaseStep } from './parse.ts'

export interface UndoOutcome {
  plan: UndoPlan | null
  reason: string | null
}

const none = (reason: string): UndoOutcome => ({ plan: null, reason })

const KEEP_TITLE: Partial<Record<ReflogKind, string>> = {
  merge: 'Undo merge',
  pull: 'Undo pull',
  reset: 'Undo reset',
  'cherry-pick': 'Undo cherry-pick',
  revert: 'Undo revert',
  rebase: 'Undo rebase',
}

function keepDetail(title: string, hash: string): string {
  const what = title.replace('Undo ', '')
  return `The branch goes back to ${shortHash(hash)}, where it was before the ${what}. Files are put back too, and uncommitted changes are kept. The undone commits stay in the reflog for a while.`
}

function planCheckout(entry: ReflogEntry, before: ReflogEntry): UndoOutcome {
  const move = checkoutMove(entry.subject)
  if (!move) return none(`Git Atlas cannot undo "${entry.subject}".`)
  const detached = isFullHash(move.from)
  const place = detached ? shortHash(move.from) : move.from
  const plan: UndoPlan = {
    mode: 'checkout',
    title: 'Undo checkout',
    detail: `Switch back to ${place}. Your commits do not change.`,
    hash: before.hash,
    ref: detached ? null : move.from,
  }
  return { plan, reason: null }
}

// The first entry of the rebase that `entries[0]` finished, so the branch can go back to where it was before it.
function beforeRebase(entries: ReflogEntry[]): ReflogEntry | null {
  const start = entries.findIndex((entry) => rebaseStep(entry.subject) === 'start')
  return start === -1 ? null : (entries[start + 1] ?? null)
}

// Works out what undoing the newest reflog entry means, from the reflog alone.
export function planUndo(entries: ReflogEntry[]): UndoOutcome {
  const [last, previous] = entries
  if (!last) return none('There is no history yet.')
  if (!previous) return none('This is the first entry of the history, so there is nothing before it.')
  if (last.kind === 'checkout') return planCheckout(last, previous)
  if (last.kind === 'other') return none(`Git Atlas cannot undo "${last.subject}".`)

  let target = previous
  if (last.kind === 'rebase') {
    const step = rebaseStep(last.subject)
    if (step !== 'finish' && step !== 'abort') return none('A rebase is in progress. Continue or abort it from the Changes tab.')
    const origin = beforeRebase(entries)
    if (!origin) return none('The start of that rebase is no longer in the reflog.')
    target = origin
  }
  if (target.hash === last.hash) return none('The last action did not move anything.')

  if (last.kind === 'commit') {
    const detail = `The commit "${entryText('commit', last.subject)}" is removed from the branch. Its changes stay staged, so nothing is lost.`
    return { plan: { mode: 'soft', title: 'Undo commit', detail, hash: target.hash, ref: null }, reason: null }
  }
  if (last.kind === 'amend') {
    const detail = 'The commit goes back to how it was before the amend. The amended changes stay staged, so nothing is lost.'
    return { plan: { mode: 'soft', title: 'Undo amend', detail, hash: target.hash, ref: null }, reason: null }
  }
  const title = KEEP_TITLE[last.kind] ?? 'Undo'
  return { plan: { mode: 'keep', title, detail: keepDetail(title, target.hash), hash: target.hash, ref: null }, reason: null }
}

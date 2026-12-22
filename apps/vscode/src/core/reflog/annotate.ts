import type { ReflogEntry } from '../model/reflog.ts'
import { checkoutMove, classify, isFullHash, parseReflog, rebaseStep, returningTo } from './parse.ts'
import type { RawReflogEntry } from './parse.ts'

const branchOf = (name: string): string | null => (isFullHash(name) ? null : name)

// Walks from the newest entry back, following the branch switches, to tell which branch each entry moved.
function branchesOf(raw: RawReflogEntry[], current: string | null): (string | null)[] {
  const branches: (string | null)[] = []
  let ctx = current
  let rebased: string | null = null
  for (const { subject } of raw) {
    const step = rebaseStep(subject)
    const move = checkoutMove(subject)
    if (move) {
      branches.push(ctx)
      ctx = branchOf(move.from)
    } else if (step === 'finish' || step === 'abort') {
      rebased = returningTo(subject) ?? ctx
      branches.push(rebased)
      ctx = null
    } else if (step === 'start') {
      branches.push(null)
      ctx = rebased
      rebased = null
    } else branches.push(step ? null : ctx)
  }
  return branches
}

export function annotate(raw: RawReflogEntry[], current: string | null): ReflogEntry[] {
  const branches = branchesOf(raw, current)
  const head = raw[0]?.hash
  return raw.map((entry, index) => {
    const branch = branches[index] ?? null
    return { ...entry, kind: classify(entry.subject), branch, restorable: current !== null && branch === current && entry.hash !== head }
  })
}

export function readEntries(text: string, current: string | null): ReflogEntry[] {
  return annotate(parseReflog(text), current)
}

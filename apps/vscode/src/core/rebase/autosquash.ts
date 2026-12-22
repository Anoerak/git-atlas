import type { RebaseAction } from '../model/rebase.ts'
import type { CommitIndex, Plan } from './plan.ts'

const MARKED = /^(fixup|squash)! (.+)$/

// The commit a `fixup! text` belongs to: the latest earlier one whose subject starts with the text, or whose hash does.
function targetOf(text: string, earlier: readonly string[], index: CommitIndex): string | null {
  for (let at = earlier.length - 1; at >= 0; at--) {
    const commit = index.get(earlier[at]!)
    if (commit && (commit.subject.startsWith(text) || commit.hash.startsWith(text))) return commit.hash
  }
  return null
}

// What `git rebase --autosquash` does: every `fixup!` and `squash!` commit goes right after the commit it names and
// melts into it. The rows git does not replay keep their places.
export function autosquashOrder(plan: Plan, index: CommitIndex): Plan {
  const replayed = plan.order.filter((hash) => plan.actions[hash] !== undefined).reverse()
  const attached = new Map<string, string[]>()
  const root = new Map<string, string>()
  const actions: Record<string, RebaseAction> = { ...plan.actions }
  replayed.forEach((hash, at) => {
    const found = MARKED.exec(index.get(hash)?.subject ?? '')
    const target = found ? targetOf(found[2]!, replayed.slice(0, at), index) : null
    if (!found || !target) return
    const top = root.get(target) ?? target
    root.set(hash, top)
    attached.set(top, [...(attached.get(top) ?? []), hash])
    actions[hash] = found[1] === 'squash' ? 'squash' : 'fixup'
  })
  if (attached.size === 0) return plan
  const sequence = replayed.filter((hash) => !root.has(hash)).flatMap((hash) => [hash, ...(attached.get(hash) ?? [])])
  const fresh = sequence.reverse()
  let next = 0
  const order = plan.order.map((hash) => (plan.actions[hash] === undefined ? hash : fresh[next++]!))
  return { ...plan, order, actions }
}

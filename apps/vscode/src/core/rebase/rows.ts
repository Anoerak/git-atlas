import type { RebaseAction, RebaseCheck } from '../model/rebase.ts'
import { groups, melts } from './groups.ts'
import type { PlanGroup } from './groups.ts'
import { splitMessage } from './message.ts'
import type { CommitIndex, Plan } from './plan.ts'

export type RowKind = 'step' | 'locked'

// What one line of the editor shows, worked out from the plan so the page only has to draw it.
export interface RowModel {
  hash: string
  kind: RowKind
  action: RebaseAction | null
  subject: string
  // The message was rewritten, by a reword or by the result of a squash.
  edited: boolean
  // The line under the subject, or null for the commit's own file counts.
  note: string | null
  warn: boolean
  status: 'ok' | 'warn' | 'none'
  // The lane joins this row to its neighbour: a squash melts a commit into the one below it.
  joinUp: boolean
  joinDown: boolean
}

const plural = (count: number): string => `${count} commits`

function conflictNote(files: readonly string[]): string {
  return `Would conflict in ${files.slice(0, 2).join(', ')}${files.length > 2 ? ` and ${files.length - 2} more` : ''}`
}

function stepNote(hash: string, group: PlanGroup | undefined, headOf: ReadonlyMap<string, PlanGroup>, index: CommitIndex, action: RebaseAction): string | null {
  const owner = headOf.get(hash)
  if (owner && owner.head !== hash) return `${action === 'fixup' ? 'Melted' : 'Squashed'} into ${index.get(owner.head)?.subject ?? owner.head.slice(0, 7)}`
  if (group && group.members.length > 0) return `Result of ${plural(group.members.length + 1)}`
  return null
}

export function buildRows(plan: Plan, index: CommitIndex, check: RebaseCheck | null, ontoLabel: string): RowModel[] {
  const all = groups(plan, index)
  const byHead = new Map(all.map((group) => [group.head, group]))
  const owner = new Map<string, PlanGroup>()
  for (const group of all) for (const hash of [group.head, ...group.members]) owner.set(hash, group)
  const checks = new Map((check?.steps ?? []).map((step) => [step.hash, step]))

  const rows = plan.order.map((hash): RowModel => {
    const commit = index.get(hash)!
    const action = plan.actions[hash] ?? null
    const trial = checks.get(hash)
    if (action === null) {
      const note = commit.kind === 'merge' ? `Not replayed: the branch is rebuilt on ${ontoLabel}, so this merge is not needed` : `Not replayed: ${ontoLabel} already has this change`
      return { hash, kind: 'locked', action, subject: commit.subject, edited: false, note, warn: false, status: 'none', joinUp: false, joinDown: false }
    }
    const group = byHead.get(hash)
    const message = group?.message ?? null
    const conflict = trial?.state === 'conflict'
    return {
      hash,
      kind: 'step',
      action,
      subject: message ? splitMessage(message).subject : commit.subject,
      edited: message !== null,
      note: conflict ? conflictNote(trial.files) : stepNote(hash, group, owner, index, action),
      warn: conflict,
      status: conflict ? 'warn' : trial?.state === 'ok' ? 'ok' : 'none',
      joinUp: false,
      joinDown: melts(action),
    }
  })
  rows.forEach((row, at) => {
    row.joinUp = at > 0 && rows[at - 1]!.joinDown
  })
  return rows
}

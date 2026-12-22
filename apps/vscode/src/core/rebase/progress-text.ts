import type { RebaseProgress } from '../model/rebase.ts'
import { shortHash } from '../model/commit.ts'

const plural = (count: number, one: string, many: string): string => (count === 1 ? one : many)

export function stepText(progress: RebaseProgress): string {
  const at = `Step ${progress.step} of ${progress.total}.`
  if (!progress.stoppedHash) return at
  return `${at} Stopped at ${shortHash(progress.stoppedHash)} ${progress.stoppedSubject}`.trimEnd()
}

export function helpText(progress: RebaseProgress, conflicts: number): string {
  const kept = progress.autostash ? ' Your stashed changes come back when the rebase ends.' : ''
  if (progress.reason === 'conflict') return `${conflicts} ${plural(conflicts, 'file has', 'files have')} conflicts. Resolve ${plural(conflicts, 'it', 'them')}, stage ${plural(conflicts, 'it', 'them')}, then continue.${kept}`
  if (progress.reason === 'edit') return `Amend the commit if you want to, then continue.${kept}`
  return `A command of the plan failed. Fix the problem, then continue.${kept}`
}

// How many of the steps have run: every segment before the current one, then the current one, then the rest.
export function segments(progress: RebaseProgress): ('done' | 'current' | 'todo')[] {
  return Array.from({ length: Math.max(progress.total, 1) }, (_, at) => (at < progress.step - 1 ? 'done' : at === progress.step - 1 ? 'current' : 'todo'))
}

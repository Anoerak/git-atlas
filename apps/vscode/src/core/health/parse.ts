import { splitRemote } from '../git/parse-refs.ts'
import { STALE_DAYS } from '../model/health.ts'
import type { HealthBranch } from '../model/health.ts'
import { protectedReason } from './protect.ts'

const HEADS = 'refs/heads/'
const REMOTES = 'refs/remotes/'
const DAY = 86400

export const HEALTH_FORMAT = ['%(refname)', '%(objectname)', '%(upstream)', '%(upstream:track)', '%(worktreepath)', '%(committerdate:unix)', '%(authorname)', '%(HEAD)'].join('%1f')

export const countsFormat = (base: string): string => `%(refname)%1f%(ahead-behind:${base})`

export interface Counts {
  ahead: number
  behind: number
}

// Output of for-each-ref with `%(ahead-behind:<base>)`: "<refname> <ahead> <behind>" per line, fields split by \x1f.
export function parseCounts(output: string): Map<string, Counts> {
  const counts = new Map<string, Counts>()
  for (const line of output.split('\n')) {
    const [name, pair] = line.split('\x1f')
    const [ahead, behind] = (pair ?? '').split(' ').map(Number)
    if (name && ahead !== undefined && behind !== undefined && !Number.isNaN(ahead) && !Number.isNaN(behind)) counts.set(name, { ahead, behind })
  }
  return counts
}

export interface HealthInput {
  remoteNames: string[]
  // Full names of the refs whose commits are all in the base.
  merged: Set<string>
  // Null when git is too old to count (before 2.41).
  counts: Map<string, Counts> | null
  // The local name of the main branch, such as "main".
  baseName: string | null
  now: number
}

export function parseHealth(output: string, input: HealthInput): HealthBranch[] {
  const branches: HealthBranch[] = []
  for (const line of output.split('\n')) {
    const [fullName, hash, upstream, track, worktree, time, author, head] = line.split('\x1f')
    if (!fullName || !hash) continue
    const local = fullName.startsWith(HEADS)
    let remote: string | null = null
    let shortName = fullName.slice(HEADS.length)
    if (!local) {
      if (!fullName.startsWith(REMOTES)) continue
      const parts = splitRemote(fullName.slice(REMOTES.length), input.remoteNames)
      if (!parts || parts.branch === 'HEAD') continue
      remote = parts.remote
      shortName = parts.branch
    }
    const current = head === '*'
    const merged = input.merged.has(fullName)
    const gone = local && /\bgone\b/.test(track ?? '')
    const counts = input.counts?.get(fullName)
    const seconds = Number(time) || 0
    branches.push({
      fullName,
      name: local ? shortName : fullName.slice(REMOTES.length),
      kind: local ? 'branch' : 'remote',
      remote,
      hash,
      time: seconds,
      author: author ?? '',
      ahead: counts?.ahead ?? null,
      behind: counts?.behind ?? null,
      upstream: upstream ? upstream.replace(REMOTES, '') : null,
      merged,
      gone,
      stale: seconds > 0 && input.now - seconds > STALE_DAYS * DAY,
      localOnly: local && !merged && (!upstream || gone),
      protectedReason: protectedReason({ name: shortName, current, otherWorktree: local && !current && !!worktree, baseName: input.baseName }),
    })
  }
  return branches
}

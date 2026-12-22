import { parseTrack } from '../../core/git/parse-track.ts'
import { baseNameOf } from '../../core/health/base.ts'
import { ACTIVITY_DAYS } from '../../core/model/tree.ts'
import type { BranchCardData, MergeCheck } from '../../core/model/tree.ts'
import { bucketActivity } from '../../core/tree/activity.ts'
import type { GitRunner } from './git-runner.ts'
import { detectBase } from './read-health.ts'
import { tryMerge } from './read-merge-preview.ts'
import { readParsedStatus } from './read-status.ts'

const FIELDS = ['%(objectname)', '%(upstream:short)', '%(upstream:track)', '%(committerdate:unix)', '%(authorname)', '%(subject)', '%(HEAD)'].join('%1f')
const DAY = 86_400
const STARTED_SCAN = 500
const ACTIVITY_SCAN = 2000

const lines = (text: string | null): string[] => (text ?? '').split('\n').filter(Boolean)

async function counts(git: GitRunner, base: string, hash: string): Promise<{ ahead: number; behind: number } | null> {
  const text = await git.probe(['rev-list', '--left-right', '--count', `${base}...${hash}`, '--'])
  const [behind, ahead] = (text ?? '').trim().split(/\s+/).map(Number)
  return behind === undefined || ahead === undefined || Number.isNaN(behind) || Number.isNaN(ahead) ? null : { ahead, behind }
}

async function localState(git: GitRunner): Promise<NonNullable<BranchCardData['local']>> {
  const [status, stashes] = await Promise.all([readParsedStatus(git), git.probe(['stash', 'list'])])
  return { staged: status.staged.length, changed: status.changed.length + status.conflicted.length, untracked: status.untracked.length, stashes: lines(stashes).length }
}

async function mergeCheck(git: GitRunner, base: string | null, remotes: string[], name: string, hash: string, ahead: number | null): Promise<{ merge: MergeCheck; conflicts: string[] }> {
  if (!base) return { merge: 'unknown', conflicts: [] }
  if (name === base || name === baseNameOf(base, remotes)) return { merge: 'self', conflicts: [] }
  if (ahead === 0) return { merge: 'merged', conflicts: [] }
  const trial = await tryMerge(git, base, hash)
  if (!trial.supported || trial.error) return { merge: 'unknown', conflicts: [] }
  return trial.conflicts.length > 0 ? { merge: 'conflict', conflicts: trial.conflicts } : { merge: 'clean', conflicts: [] }
}

// Everything the hover card of a branch shows. `name` is as the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
export async function readBranchCard(git: GitRunner, name: string): Promise<BranchCardData> {
  const isLocal = (await git.probe(['rev-parse', '--verify', '-q', `refs/heads/${name}`])) !== null
  const text = await git.run(['for-each-ref', `--format=${FIELDS}`, `${isLocal ? 'refs/heads/' : 'refs/remotes/'}${name}`])
  const [hash, upstream, track, time, author, subject, head] = text.replace(/\n$/, '').split('\x1f')
  if (!hash) throw new Error(`Branch ${name} was not found.`)
  const remotes = lines(await git.probe(['remote']))
  const base = await detectBase(git, null, remotes)
  const against = base && base !== name ? await counts(git, base, hash) : null
  const now = Math.floor(Date.now() / 1000)
  const [started, recent, merge, local] = await Promise.all([
    base && against && against.ahead > 0 ? git.probe(['log', '--format=%at', `--max-count=${STARTED_SCAN}`, `${base}..${hash}`, '--']) : Promise.resolve(null),
    // The branch's own commits; the main branch itself counts everything it has.
    git.probe(['log', '--format=%at', `--since=${now - ACTIVITY_DAYS * DAY}`, `--max-count=${ACTIVITY_SCAN}`, base && base !== name && against ? `${base}..${hash}` : hash, '--']),
    mergeCheck(git, base, remotes, name, hash, against?.ahead ?? null),
    head === '*' ? localState(git) : Promise.resolve(null),
  ])
  const activity = bucketActivity(lines(recent).map(Number), now)
  const tracked = upstream ? parseTrack(track ?? '') : null
  return {
    name,
    kind: isLocal ? 'branch' : 'remote',
    current: head === '*',
    hash,
    subject: subject ?? '',
    author: author ?? '',
    time: Number(time) || 0,
    upstream: upstream && tracked ? { name: upstream, ...tracked } : null,
    base,
    baseAhead: against?.ahead ?? null,
    baseBehind: against?.behind ?? null,
    startedTime: Number(lines(started).at(-1)) || null,
    merge: merge.merge,
    conflicts: merge.conflicts,
    local,
    activity,
    activityTotal: activity.reduce((sum, count) => sum + count, 0),
  }
}

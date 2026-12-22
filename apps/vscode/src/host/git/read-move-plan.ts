import { PLAN_LIST_LENGTH } from '../../core/model/move.ts'
import type { MoveKind, MovePlan, PlanCommit } from '../../core/model/move.ts'
import type { GitRunner } from './git-runner.ts'
import { readParsedStatus } from './read-status.ts'

async function listed(git: GitRunner, range: string): Promise<{ commits: PlanCommit[]; count: number }> {
  const [text, count] = await Promise.all([
    git.run(['log', '--format=%H%x1f%s', `--max-count=${PLAN_LIST_LENGTH}`, range, '--']),
    git.run(['rev-list', '--count', range, '--']),
  ])
  const commits = text.split('\n').filter(Boolean).map((line) => {
    const [hash, subject] = line.split('\x1f')
    return { hash: hash ?? '', subject: subject ?? '' }
  })
  return { commits, count: Number(count.trim()) || 0 }
}

function kindOf(from: string, to: string, adds: number, leaves: number): MoveKind {
  if (from === to) return 'same'
  if (leaves === 0) return 'forward'
  return adds === 0 ? 'back' : 'diverged'
}

async function upstreamOf(git: GitRunner, branch: string): Promise<MovePlan['upstream']> {
  const ref = (await git.probe(['for-each-ref', '--format=%(upstream)', `refs/heads/${branch}`]))?.trim()
  if (!ref) return null
  const hash = (await git.probe(['rev-parse', '--verify', '-q', ref]))?.trim()
  return hash ? { name: ref.replace(/^refs\/remotes\//, ''), hash } : null
}

export async function readMovePlan(git: GitRunner, branch: string, to: string): Promise<MovePlan> {
  const [from, target, headName, status, upstream] = await Promise.all([
    git.run(['rev-parse', '--verify', `refs/heads/${branch}`]),
    git.run(['rev-parse', '--verify', `${to}^{commit}`]),
    git.probe(['symbolic-ref', '--short', '-q', 'HEAD']),
    readParsedStatus(git),
    upstreamOf(git, branch),
  ])
  const tip = from.trim()
  const hash = target.trim()
  const [adds, leaves, subject] = await Promise.all([listed(git, `${tip}..${hash}`), listed(git, `${hash}..${tip}`), git.run(['show', '-s', '--format=%s', hash, '--'])])
  return {
    branch,
    current: headName?.trim() === branch,
    from: tip,
    to: hash,
    subject: subject.trim(),
    kind: kindOf(tip, hash, adds.count, leaves.count),
    adds: adds.commits,
    addCount: adds.count,
    leaves: leaves.commits,
    leaveCount: leaves.count,
    upstream,
    uncommitted: status.staged.length + status.changed.length + status.untracked.length + status.conflicted.length,
  }
}

import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'

const DAY = 86400
const IDENTITY = { GIT_AUTHOR_NAME: 'Tomás Reyes', GIT_AUTHOR_EMAIL: 'tomas@lumen-labs.example', GIT_COMMITTER_NAME: 'Tomás Reyes', GIT_COMMITTER_EMAIL: 'tomas@lumen-labs.example' }

const git = (repo, args, env = {}) => execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8', env: { ...process.env, ...IDENTITY, ...env } }).trim()
const isoDaysAgo = (days) => new Date(Date.now() - days * DAY * 1000).toISOString().slice(0, 19)

// An empty commit on top of main, dated in the past, without checking anything out. Nothing here touches the network.
function branchFrom(repo, name, days, message) {
  const date = isoDaysAgo(days)
  const hash = git(repo, ['commit-tree', 'main^{tree}', '-p', 'main', '-m', message], { GIT_AUTHOR_DATE: date, GIT_COMMITTER_DATE: date })
  git(repo, ['update-ref', `refs/heads/${name}`, hash])
  return hash
}

// Branches a cleanup meets: a stale spike that is also on the remote, an old local-only branch, and one whose remote branch is gone.
export function seedHealth(repo) {
  const spike = branchFrom(repo, 'spike/redis-cluster', 210, 'Try Redis Cluster for the token bucket')
  git(repo, ['update-ref', 'refs/remotes/origin/spike/redis-cluster', spike])
  branchFrom(repo, 'chore/drop-node-22', 140, 'Drop Node 22 from the CI matrix')
  branchFrom(repo, 'feature/legacy-export', 12, 'Export audit log as CSV')
  for (const name of ['spike/redis-cluster', 'feature/legacy-export']) {
    git(repo, ['config', `branch.${name}.remote`, 'origin'])
    git(repo, ['config', `branch.${name}.merge`, `refs/heads/${name}`])
  }
}

// The HEAD reflog of a few days of work on feature/rate-limiter, written as git would have.
export function seedReflog(repo) {
  const commits = git(repo, ['log', '--first-parent', '--format=%H', '-6']).split('\n').reverse()
  const [, skeleton, bucket, window, merge, tests, headers] = [git(repo, ['rev-parse', `${commits[0]}^`]), ...commits]
  const base = git(repo, ['rev-parse', `${skeleton}^`])
  const main = git(repo, ['rev-parse', 'main'])
  const steps = [
    [base, base, 'checkout: moving from main to feature/rate-limiter', 3.6],
    [base, skeleton, 'commit: Add rate-limit middleware skeleton', 3.5],
    [skeleton, bucket, 'commit: Add Redis-backed token bucket', 3.1],
    [bucket, main, 'checkout: moving from feature/rate-limiter to main', 2.4],
    [main, bucket, 'checkout: moving from main to feature/rate-limiter', 2.3],
    [bucket, window, 'commit: Add sliding-window limiter with per-key quotas', 1.8],
    [window, merge, "merge main: Merge made by the 'ort' strategy.", 1.1],
    [merge, tests, 'commit: Cover limiter edge cases with table-driven tests', 0.4],
    [tests, headers, 'commit: Expose rate-limit headers on 429 responses', 0.08],
  ]
  const lines = steps.map(([from, to, message, days]) => `${from} ${to} Mira Kovac <mira@lumen-labs.example> ${Math.floor(Date.now() / 1000 - days * DAY)} +0000\t${message}`)
  writeFileSync(join(git(repo, ['rev-parse', '--git-dir']).startsWith('/') ? git(repo, ['rev-parse', '--git-dir']) : join(repo, git(repo, ['rev-parse', '--git-dir'])), 'logs', 'HEAD'), `${lines.join('\n')}\n`)
}

// A real rebase that stops on its conflict, as a run from the editor does. Local only.
export function seedStoppedRebase(repo) {
  try {
    git(repo, ['rebase', '-i', '--autostash', '--no-autosquash', 'main'], { GIT_SEQUENCE_EDITOR: 'true' })
  } catch {
    // It stops on the conflict, which is the point.
  }
}

export const abortRebase = (repo) => git(repo, ['rebase', '--abort'])

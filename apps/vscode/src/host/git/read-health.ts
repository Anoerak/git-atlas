import { baseNameOf } from '../../core/health/base.ts'
import { HEALTH_FORMAT, countsFormat, parseCounts, parseHealth } from '../../core/health/parse.ts'
import { STALE_DAYS } from '../../core/model/health.ts'
import type { HealthData } from '../../core/model/health.ts'
import type { GitRunner } from './git-runner.ts'

const FALLBACK_BASES = ['main', 'master', 'develop', 'trunk']

const origin = (remotes: string[]): string[] => [...remotes].sort((a, b) => Number(b === 'origin') - Number(a === 'origin'))

// The commit a ref points to; null when there is no such ref.
async function commitOf(git: GitRunner, ref: string): Promise<string | null> {
  return (await git.probe(['rev-parse', '--verify', '-q', `${ref}^{commit}`]))?.trim() || null
}

// The branch the others are compared with: the one the user chose, then the remote's default branch, then a branch with a common name.
export async function detectBase(git: GitRunner, wanted: string | null, remotes: string[]): Promise<string | null> {
  if (wanted && (await commitOf(git, wanted))) return wanted
  for (const remote of origin(remotes)) {
    const head = (await git.probe(['symbolic-ref', '-q', '--short', `refs/remotes/${remote}/HEAD`]))?.trim()
    if (head && (await commitOf(git, head))) return head
  }
  for (const name of FALLBACK_BASES) {
    for (const remote of origin(remotes)) if (await commitOf(git, `refs/remotes/${remote}/${name}`)) return `${remote}/${name}`
    if (await commitOf(git, `refs/heads/${name}`)) return name
  }
  return null
}

export async function readHealth(git: GitRunner, wantedBase: string | null): Promise<HealthData> {
  const remotes = ((await git.probe(['remote'])) ?? '').split('\n').map((name) => name.trim()).filter(Boolean)
  const base = await detectBase(git, wantedBase, remotes)
  // The hash goes into the format string, so a ref name with odd characters cannot break it.
  const tip = base ? await commitOf(git, base) : null
  const [text, mergedText, countsText] = await Promise.all([
    git.run(['for-each-ref', `--format=${HEALTH_FORMAT}`, 'refs/heads', 'refs/remotes']),
    tip ? git.probe(['for-each-ref', `--merged=${tip}`, '--format=%(refname)', 'refs/heads', 'refs/remotes']) : Promise.resolve(null),
    // Needs git 2.41; without it the dialog shows no counts.
    tip ? git.probe(['for-each-ref', `--format=${countsFormat(tip)}`, 'refs/heads', 'refs/remotes']) : Promise.resolve(null),
  ])
  const branches = parseHealth(text, {
    remoteNames: remotes,
    merged: new Set((mergedText ?? '').split('\n').filter(Boolean)),
    counts: countsText === null ? null : parseCounts(countsText),
    baseName: baseNameOf(base, remotes),
    now: Math.floor(Date.now() / 1000),
  })
  return { base, staleDays: STALE_DAYS, branches }
}

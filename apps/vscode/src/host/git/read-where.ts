import { branchOfRev } from '../../core/git/parse-contains.ts'
import { baseNameOf } from '../../core/health/base.ts'
import { buildWhere } from '../../core/tree/where.ts'
import type { CommitInfo, WhereData } from '../../core/tree/where.ts'
import type { GitRunner } from './git-runner.ts'
import { detectBase } from './read-health.ts'
import { readContaining } from './read-card.ts'

const INFO_FORMAT = '%H%x1f%an%x1f%at%x1f%s'
const FIRST_PARENT_LIMIT = 20_000
const REACHED_LIMIT = 3

const lines = (text: string | null): string[] => (text ?? '').split('\n').filter(Boolean)

function parseInfo(line: string | undefined): CommitInfo | null {
  const [hash, author, time, subject] = (line ?? '').split('\x1f')
  return hash ? { hash, author: author ?? '', time: Number(time) || 0, subject: subject ?? '' } : null
}

async function infoOf(git: GitRunner, hash: string): Promise<CommitInfo> {
  const info = parseInfo((await git.probe(['show', '-s', `--format=${INFO_FORMAT}`, hash, '--']))?.trim())
  if (!info) throw new Error(`Commit ${hash} was not found.`)
  return info
}

const isAncestor = async (git: GitRunner, hash: string, of: string): Promise<boolean> => (await git.probe(['merge-base', '--is-ancestor', hash, of])) !== null

// The commit on the first-parent line of `tip` where `hash` came in: the oldest one that can reach it. Null when the tip does
// not contain it, or when the line is longer than the scan and the entry point is further back.
async function entryOn(git: GitRunner, hash: string, tip: string): Promise<string | null> {
  const line = lines(await git.probe(['rev-list', '--first-parent', `--max-count=${FIRST_PARENT_LIMIT}`, tip, '--']))
  if (line.length === 0 || !(await isAncestor(git, hash, line[0]!))) return null
  let low = 0
  let high = line.length - 1
  while (low < high) {
    const middle = Math.ceil((low + high) / 2)
    if (await isAncestor(git, hash, line[middle]!)) low = middle
    else high = middle - 1
  }
  return low === line.length - 1 && line.length === FIRST_PARENT_LIMIT ? null : line[low]!
}

async function writtenOn(git: GitRunner, hash: string): Promise<string | null> {
  for (const pattern of ['refs/heads/*', 'refs/remotes/*']) {
    const name = branchOfRev((await git.probe(['name-rev', '--name-only', '--no-undefined', `--refs=${pattern}`, hash])) ?? '')
    if (name) return name
  }
  return null
}

async function tagsOf(git: GitRunner, args: string[]): Promise<{ name: string; time: number }[]> {
  const text = await git.probe(['for-each-ref', ...args, '--format=%(refname:short)%1f%(creatordate:unix)', 'refs/tags'])
  return lines(text).map((line) => {
    const [name, time] = line.split('\x1f')
    return { name: name ?? '', time: Number(time) || 0 }
  })
}

// Where a commit went: who has it, how it got into the main branch and the others, and the first tag that carries it.
export async function readWhere(git: GitRunner, hash: string): Promise<WhereData> {
  const commit = await infoOf(git, hash)
  const remotes = lines(await git.probe(['remote']))
  // The main branch as you have it: the local branch of that name when there is one, else the remote's.
  const detected = await detectBase(git, null, remotes)
  const localName = detected ? baseNameOf(detected, remotes) : null
  const base = localName && (await git.probe(['rev-parse', '--verify', '-q', `refs/heads/${localName}`])) !== null ? localName : detected
  const [contains, all, written, tags, latest] = await Promise.all([
    readContaining(git, commit.hash),
    git.probe(['for-each-ref', '--format=%(refname:short)', 'refs/heads', 'refs/remotes']),
    writtenOn(git, commit.hash),
    tagsOf(git, ['--contains', commit.hash, '--sort=creatordate']),
    tagsOf(git, ['--sort=-creatordate', '--count=1']),
  ])
  const have = [...contains.branches, ...contains.remotes]
  const missing = lines(all).filter((name) => !name.endsWith('/HEAD') && !have.includes(name))
  const inBase = base !== null && have.includes(base)
  const entry = base && inBase ? await entryOn(git, commit.hash, base) : null
  const merge = entry && entry !== commit.hash ? await infoOf(git, entry) : null
  const skip = new Set([base, base ? baseNameOf(base, remotes) : null, written])
  const others = contains.branches.filter((name) => !skip.has(name)).concat(contains.remotes.filter((name) => !skip.has(name) && !contains.branches.includes(name.slice(name.indexOf('/') + 1))))
  const reached: { branch: string; via: CommitInfo }[] = []
  for (const branch of others.slice(0, REACHED_LIMIT)) {
    const via = await entryOn(git, commit.hash, branch)
    if (via && via !== commit.hash) reached.push({ branch, via: await infoOf(git, via) })
  }
  return buildWhere({ commit, base, inBase, direct: entry === commit.hash, writtenOn: written, merge, reached, have, missing, tags, latestTag: latest[0] ?? null }, Date.now())
}

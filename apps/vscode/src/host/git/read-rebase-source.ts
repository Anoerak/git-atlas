import { badgesFor, indexBadges } from '../../core/graph/badges.ts'
import { MAX_REBASE_COMMITS } from '../../core/model/rebase.ts'
import type { RebaseCommit, RebaseKind, RebaseSource } from '../../core/model/rebase.ts'
import { avatarKey } from './avatar-key.ts'
import type { GitRunner } from './git-runner.ts'
import { readOperation } from './read-operation.ts'
import { readRefs } from './read-refs.ts'
import { readParsedStatus } from './read-status.ts'

// What the host knows from VS Code and passes in, so this file only needs git.
export interface RebaseDefaults {
  autostash: boolean
  backup: boolean
  forcePushAllowed: boolean
}

const FIELD = '\x1f'
const RECORD = '\x1e'
const FORMAT = ['%m', '%H', '%P', '%an', '%ae', '%at', '%s', '%b'].join('%x1f') + '%x1e'
// Newest first; `=` marks the commits whose change the base has already, `>` the others.
const RANGE = ['--topo-order', '--cherry-mark', '--right-only']
const MERGE_MARK = '>'
const EQUAL_MARK = '='

interface Row {
  mark: string
  commit: Omit<RebaseCommit, 'pushed' | 'files' | 'additions' | 'deletions' | 'badges' | 'kind'>
  parents: number
}

function parseRows(output: string): Row[] {
  const rows: Row[] = []
  for (const record of output.split(RECORD)) {
    const fields = record.replace(/^\n/, '').split(FIELD)
    const [mark, hash, parents, authorName, authorEmail, authorTime, subject] = fields
    if (!hash) continue
    const body = fields.slice(7).join(FIELD).trim()
    const email = authorEmail ?? ''
    rows.push({ mark: mark ?? MERGE_MARK, parents: parents ? parents.split(' ').length : 0, commit: { hash, subject: subject ?? '', body, authorName: authorName ?? '', authorEmail: email, authorTime: Number(authorTime) || 0, avatar: avatarKey(email) } })
  }
  return rows
}

interface Stat {
  files: number
  additions: number
  deletions: number
}

// `git log --numstat` with a marker line per commit.
function parseStats(output: string): Map<string, Stat> {
  const stats = new Map<string, Stat>()
  for (const block of output.split(RECORD)) {
    const [hash, ...lines] = block.split('\n').filter((line) => line !== '')
    if (!hash) continue
    const stat: Stat = { files: 0, additions: 0, deletions: 0 }
    for (const line of lines) {
      const [added, removed] = line.split('\t')
      stat.files++
      stat.additions += Number(added) || 0
      stat.deletions += Number(removed) || 0
    }
    stats.set(hash, stat)
  }
  return stats
}

const kindOf = (row: Row): RebaseKind => (row.parents > 1 ? 'merge' : row.mark === EQUAL_MARK ? 'upstream' : 'pick')

function empty(branch: string, headHash: string, label: string, error: string, defaults: RebaseDefaults): RebaseSource {
  const nobody = { hash: '', subject: '', body: '', authorName: '', authorEmail: '', authorTime: 0, avatar: '', kind: 'pick' as const, pushed: false, files: 0, additions: 0, deletions: 0, badges: [] }
  return { branch, headHash, label, base: nobody, commits: [], upstream: null, stashable: 0, untracked: 0, autoSquash: false, forcePushAllowed: defaults.forcePushAllowed, autostash: defaults.autostash, backup: defaults.backup, backupName: '', error }
}

export async function freeBackupName(git: GitRunner, branch: string): Promise<string> {
  for (let attempt = 1; ; attempt++) {
    const name = `${branch}-before-rebase${attempt === 1 ? '' : `-${attempt}`}`
    if ((await git.probe(['rev-parse', '--verify', '--quiet', `refs/heads/${name}`])) === null) return name
  }
}

export async function readRebaseSource(git: GitRunner, onto: string, defaults: RebaseDefaults): Promise<RebaseSource> {
  const branch = (await git.probe(['symbolic-ref', '--short', '-q', 'HEAD']))?.trim()
  const headHash = (await git.probe(['rev-parse', '--verify', '-q', 'HEAD']))?.trim() ?? ''
  // A stopped rebase leaves HEAD detached, so the operation has to be named before the missing branch is.
  const operation = await readOperation(git)
  if (operation) return empty(branch ?? '', headHash, onto, `A ${operation} is in progress. Finish or abort it before starting a rebase.`, defaults)
  if (!branch) return empty('', headHash, onto, 'Check out a branch before rebasing it.', defaults)
  const ontoHash = (await git.probe(['rev-parse', '--verify', '--quiet', `${onto}^{commit}`]))?.trim()
  if (!ontoHash) return empty(branch, headHash, onto, `${onto} is not a commit of this repository.`, defaults)
  if (ontoHash === headHash) return empty(branch, headHash, onto, `${branch} is already at ${onto}, so there is nothing to rebase.`, defaults)

  const range = [...RANGE, `${ontoHash}...${headHash}`]
  const count = Number((await git.run(['rev-list', '--count', '--right-only', `${ontoHash}...${headHash}`])).trim())
  if (count > MAX_REBASE_COMMITS) return empty(branch, headHash, onto, `${count} commits sit above ${onto}. Choose a base closer to the branch: the editor handles up to ${MAX_REBASE_COMMITS}.`, defaults)

  const upstream = (await git.probe(['rev-parse', '--abbrev-ref', '--symbolic-full-name', '@{u}']))?.trim() || null
  const [log, numstat, baseLog, refs, status, pushedText, autoSquash, backupName] = await Promise.all([
    git.run(['log', ...range, `--format=${FORMAT}`, '--']),
    git.run(['log', ...range, '--no-merges', '--numstat', `--format=${RECORD}%H`, '--']),
    git.run(['log', '-1', `--format=${FORMAT}`, ontoHash, '--']),
    readRefs(git),
    readParsedStatus(git),
    upstream ? git.probe(['rev-list', upstream, `^${ontoHash}`]) : Promise.resolve(null),
    git.probe(['config', '--type=bool', '--get', 'rebase.autoSquash']),
    freeBackupName(git, branch),
  ])
  const rows = parseRows(log)
  if (!rows.some((row) => kindOf(row) === 'pick')) return empty(branch, headHash, onto, `${branch} has no commit that ${onto} lacks, so there is nothing to rebase.`, defaults)

  const index = indexBadges(refs, true, false)
  const stats = parseStats(numstat)
  const pushed = new Set((pushedText ?? '').split('\n').filter(Boolean))
  const build = (row: Row, kind: RebaseKind, wasPushed: boolean): RebaseCommit => ({ ...row.commit, kind, pushed: wasPushed, ...(stats.get(row.commit.hash) ?? { files: 0, additions: 0, deletions: 0 }), badges: badgesFor(row.commit.hash, index) })
  const baseRow = parseRows(baseLog)[0]!
  return {
    branch,
    headHash,
    label: onto,
    base: build(baseRow, 'pick', false),
    commits: rows.map((row) => build(row, kindOf(row), pushed.has(row.commit.hash))),
    upstream,
    stashable: status.staged.length + status.changed.length,
    untracked: status.untracked.length,
    autoSquash: autoSquash?.trim() === 'true',
    forcePushAllowed: defaults.forcePushAllowed,
    autostash: defaults.autostash,
    backup: defaults.backup,
    backupName,
    error: null,
  }
}

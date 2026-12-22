import { parseConflicts } from '../../core/git/parse-merge-tree.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { PickFile, PickPlan } from '../../core/model/pick.ts'
import type { FileChange } from '../../core/model/status.ts'
import { GitError } from './git-runner.ts'
import type { GitRunner } from './git-runner.ts'
import { emptyTree, readDiffFiles } from './read-diff.ts'
import { readParsedStatus } from './read-status.ts'

const NO_MERGE_BASE_OPTION = 129

interface Trial {
  supported: boolean
  conflicts: string[]
  error: string | null
  // The tree of the result when it applies cleanly.
  tree: string | null
}

const isAncestor = async (git: GitRunner, hash: string, of: string): Promise<boolean> => (await git.probe(['merge-base', '--is-ancestor', hash, of])) !== null

// The parent the commit is applied against, or the empty tree for a root commit.
export async function parentOf(git: GitRunner, hash: string): Promise<{ parent: string; merge: boolean }> {
  const parents = (await git.run(['rev-list', '--parents', '-n', '1', hash, '--'])).trim().split(' ').slice(1)
  return { parent: parents[0] ?? (await emptyTree(git)), merge: parents.length > 1 }
}

// Builds the result of the pick as a tree object without touching the index, the work tree or any ref.
export async function tryPick(git: GitRunner, parent: string, target: string, hash: string): Promise<Trial> {
  try {
    const output = await git.run(['merge-tree', '--write-tree', '--name-only', '--no-messages', '-z', `--merge-base=${parent}`, target, hash])
    return { supported: true, conflicts: [], error: null, tree: output.split('\0')[0]?.trim() || null }
  } catch (error) {
    if (!(error instanceof GitError)) throw error
    if (error.code === NO_MERGE_BASE_OPTION) return { supported: false, conflicts: [], error: null, tree: null }
    const conflicts = error.code === 1 ? parseConflicts(error.stdout) : null
    return conflicts ? { supported: true, conflicts, error: null, tree: null } : { supported: true, conflicts: [], error: error.message.replace(/^(fatal|merge-tree): /, ''), tree: null }
  }
}

async function reasonFor(git: GitRunner, path: string, target: string, changes: FileChange[]): Promise<string> {
  if (changes.find((change) => change.path === path)?.status === 'D') return `deleted here, changed on ${target}`
  const there = await git.probe(['cat-file', '-e', `${target}:${path}`])
  return there === null ? `edited here, missing on ${target}` : 'changed on both sides'
}

// When a file is missing on the target, the commit that creates it is usually the one that has to go first.
async function creatorNote(git: GitRunner, hash: string, target: string, path: string): Promise<string | null> {
  const creator = (await git.probe(['log', '-1', '--diff-filter=A', '--format=%H', hash, '--', path]))?.trim()
  if (!creator || creator === hash || (await isAncestor(git, creator, target))) return null
  return `The file is created by ${shortHash(creator)}, which ${target} does not have either`
}

export async function readPickPlan(git: GitRunner, hash: string, target: string): Promise<PickPlan> {
  const [message, subject, targetTip, headName, alreadyHas, { parent, merge }, status] = await Promise.all([
    git.run(['show', '-s', '--format=%B', hash, '--']),
    git.run(['show', '-s', '--format=%s', hash, '--']),
    git.run(['rev-parse', '--verify', `refs/heads/${target}`]),
    git.probe(['symbolic-ref', '--short', '-q', 'HEAD']),
    isAncestor(git, hash, target),
    parentOf(git, hash),
    readParsedStatus(git),
  ])
  const changes = await readDiffFiles(git, [parent, hash])
  const trial = alreadyHas ? { supported: true, conflicts: [], error: null, tree: null } : await tryPick(git, parent, target, hash)
  const empty = trial.tree !== null && trial.tree === (await git.run(['rev-parse', `${targetTip.trim()}^{tree}`])).trim()
  const bad = new Set(trial.conflicts)
  const files: PickFile[] = []
  for (const change of changes) {
    const conflict = bad.has(change.path) ? await reasonFor(git, change.path, target, changes) : null
    files.push({ path: change.path, additions: change.additions, deletions: change.deletions, conflict })
  }
  files.sort((a, b) => Number(b.conflict !== null) - Number(a.conflict !== null))
  const missing = files.find((file) => file.conflict?.startsWith('edited here, missing'))
  return {
    ...trial,
    hash,
    subject: subject.trim(),
    message,
    merge,
    target,
    targetTip: targetTip.trim(),
    current: headName?.trim() === target,
    alreadyHas,
    empty,
    files,
    note: missing ? await creatorNote(git, hash, target, missing.path) : null,
    uncommitted: status.staged.length + status.changed.length + status.untracked.length + status.conflicted.length,
  }
}

import { parseConflicts } from '../../core/git/parse-merge-tree.ts'
import type { MergePreviewData } from '../../core/model/merge.ts'
import { GitError } from './git-runner.ts'
import type { GitRunner } from './git-runner.ts'
import { readDiffFiles, totalLines } from './read-diff.ts'
import { readParsedStatus } from './read-status.ts'

const INCOMING_LIST = 5
const NO_WRITE_TREE = 129

export interface Trial {
  supported: boolean
  conflicts: string[]
  error: string | null
}

// Git prints conflicts on stdout and exits 1; an unknown option exits 129, which means git is older than 2.38.
export async function tryMerge(git: GitRunner, base: string, target: string): Promise<Trial> {
  const args = ['merge-tree', '--write-tree', '--name-only', '--no-messages', '-z', base, target]
  try {
    await git.run(args)
    return { supported: true, conflicts: [], error: null }
  } catch (error) {
    if (!(error instanceof GitError)) throw error
    if (error.code === NO_WRITE_TREE) return { supported: false, conflicts: [], error: null }
    const conflicts = error.code === 1 ? parseConflicts(error.stdout) : null
    return conflicts ? { supported: true, conflicts, error: null } : { supported: true, conflicts: [], error: error.message.replace(/^(fatal|merge-tree): /, '') }
  }
}

async function workTreePaths(git: GitRunner): Promise<{ all: string[]; staged: string[] }> {
  const status = await readParsedStatus(git)
  const paths = (files: { path: string }[]) => files.map((file) => file.path)
  return { all: paths([...status.staged, ...status.changed, ...status.untracked, ...status.conflicted]), staged: paths(status.staged) }
}

// Works out what `git merge <target>` on `base` would do, without touching the index, the work tree or any ref.
export async function readMergePreview(git: GitRunner, base: string, target: string): Promise<MergePreviewData> {
  const fastForward = (await git.probe(['merge-base', '--is-ancestor', base, target])) !== null
  const [trial, incoming, count, files, dirty] = await Promise.all([
    fastForward ? { supported: true, conflicts: [], error: null } : tryMerge(git, base, target),
    git.run(['log', '--format=%H', `--max-count=${INCOMING_LIST}`, `${base}..${target}`, '--']),
    git.run(['rev-list', '--count', `${base}..${target}`, '--']),
    // Unrelated histories have no merge base to diff from; tryMerge already reports why.
    readDiffFiles(git, [`${base}...${target}`]).catch(() => []),
    workTreePaths(git),
  ])
  const { additions, deletions } = totalLines(files)
  const touched = new Set(files.flatMap((file) => [file.path, ...(file.oldPath ? [file.oldPath] : [])]))
  return {
    ...trial,
    base,
    target,
    incoming: incoming.split('\n').filter(Boolean),
    incomingCount: Number(count.trim()) || 0,
    files: files.length,
    additions,
    deletions,
    fastForward,
    overlap: dirty.all.filter((path) => touched.has(path)),
    staged: dirty.staged,
    uncommitted: dirty.all.length,
  }
}

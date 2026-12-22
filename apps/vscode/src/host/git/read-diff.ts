import { parseNameStatus, parseNumstat, totalLines, withStats } from '../../core/git/parse-diff.ts'
import type { FileChange } from '../../core/model/status.ts'
import type { GitRunner } from './git-runner.ts'

const emptyTrees = new WeakMap<GitRunner, Promise<string>>()

// The empty tree is the base for a root commit; asking git keeps this right for sha256 repositories.
export function emptyTree(git: GitRunner): Promise<string> {
  let cached = emptyTrees.get(git)
  if (!cached) {
    cached = git.run(['hash-object', '-t', 'tree', '--stdin'], { stdin: '' }).then((text) => text.trim())
    emptyTrees.set(git, cached)
  }
  return cached
}

const DIFF_FLAGS = ['-z', '-M', '--no-color', '--no-ext-diff']

// `revisions` are the arguments git diff takes: one revision for the working tree, `a b`, or `a...b`.
export async function readDiffFiles(git: GitRunner, revisions: string[]): Promise<FileChange[]> {
  const [names, stats] = await Promise.all([git.run(['diff', '--name-status', ...DIFF_FLAGS, ...revisions, '--']), git.run(['diff', '--numstat', ...DIFF_FLAGS, ...revisions, '--'])])
  return withStats(parseNameStatus(names), parseNumstat(stats))
}

export { totalLines }

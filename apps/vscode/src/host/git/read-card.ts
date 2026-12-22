import { parseContaining } from '../../core/git/parse-contains.ts'
import type { CommitCardData } from '../../core/model/tree.ts'
import type { GitRunner } from './git-runner.ts'
import { readCommit } from './read-commit.ts'

// The refs that can reach a commit, as short names.
export async function readContaining(git: GitRunner, hash: string) {
  const text = await git.probe(['for-each-ref', '--contains', hash, '--format=%(refname)', 'refs/heads', 'refs/remotes', 'refs/tags'])
  return parseContaining(text ?? '')
}

export async function readCommitCard(git: GitRunner, hash: string): Promise<CommitCardData> {
  const [view, refs] = await Promise.all([readCommit(git, hash), readContaining(git, hash)])
  return { ...view, ...refs }
}

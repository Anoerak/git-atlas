import { DETAIL_FORMAT, parseDetail } from '../../core/git/parse-log.ts'
import type { CommitView } from '../../core/protocol/messages.ts'
import { avatarKey } from './avatar-key.ts'
import type { GitRunner } from './git-runner.ts'
import { emptyTree, readDiffFiles } from './read-diff.ts'

export async function readCommit(git: GitRunner, hash: string): Promise<CommitView> {
  const text = await git.run(['log', '-1', '-z', '--no-color', `--format=${DETAIL_FORMAT}`, hash, '--'])
  const detail = parseDetail(text)
  if (!detail) throw new Error(`Commit ${hash} was not found.`)
  const base = detail.parents[0] ?? (await emptyTree(git))
  return { detail, files: await readDiffFiles(git, [base, hash]), authorAvatar: avatarKey(detail.authorEmail) }
}

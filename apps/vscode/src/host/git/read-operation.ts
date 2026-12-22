import { access } from 'node:fs/promises'
import { join } from 'node:path'
import type { OperationKind } from '../../core/model/status.ts'
import type { GitRunner } from './git-runner.ts'

const MARKERS: [OperationKind, string][] = [
  ['rebase', 'rebase-merge'],
  ['rebase', 'rebase-apply'],
  ['merge', 'MERGE_HEAD'],
  ['cherry-pick', 'CHERRY_PICK_HEAD'],
  ['revert', 'REVERT_HEAD'],
]

const exists = (path: string) => access(path).then(() => true, () => false)

export async function readOperation(git: GitRunner): Promise<OperationKind | null> {
  const gitDir = (await git.probe(['rev-parse', '--absolute-git-dir']))?.trim()
  if (!gitDir) return null
  for (const [kind, marker] of MARKERS) if (await exists(join(gitDir, marker))) return kind
  return null
}

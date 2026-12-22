import type { GitRunner } from './git-runner.ts'

// The checked-out branch; null when HEAD is detached.
export async function currentBranchOf(git: GitRunner): Promise<string | null> {
  return (await git.probe(['symbolic-ref', '--short', '-q', 'HEAD']))?.trim() || null
}

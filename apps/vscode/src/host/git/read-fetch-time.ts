import { stat } from 'node:fs/promises'
import { resolve } from 'node:path'
import type { GitRunner } from './git-runner.ts'

// Fetch and pull both rewrite FETCH_HEAD, even when nothing new arrived.
export async function readFetchedAt(git: GitRunner): Promise<number | null> {
  const path = (await git.probe(['rev-parse', '--git-path', 'FETCH_HEAD']))?.trim()
  if (!path) return null
  return stat(resolve(git.cwd, path)).then((info) => info.mtimeMs, () => null)
}

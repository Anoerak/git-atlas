import type { FileChange } from '../../core/model/status.ts'
import { request } from '../rpc.ts'
import { patch, rb } from './store.ts'

const asking = new Set<string>()

// Fetches the files of commits the panel is about to show; each is asked for once, then the page draws again.
export function ensureDetails(hashes: readonly string[]): void {
  for (const hash of hashes) {
    if (rb.details.has(hash) || asking.has(hash)) continue
    asking.add(hash)
    void request('commit', { repo: rb.repo, hash })
      .then((view) => rb.details.set(hash, view))
      .catch(() => undefined)
      .finally(() => {
        asking.delete(hash)
        patch({})
      })
  }
}

// The files of several commits as one list: a path keeps the status of the first commit that touched it, and the counts add up
// per commit, so only the paths are shown for a squash.
export function unionFiles(hashes: readonly string[]): FileChange[] {
  const seen = new Map<string, FileChange>()
  for (const hash of hashes) for (const file of rb.details.get(hash)?.files ?? []) if (!seen.has(file.path)) seen.set(file.path, file)
  return [...seen.values()].sort((a, b) => a.path.localeCompare(b.path))
}

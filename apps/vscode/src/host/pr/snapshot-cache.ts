import type * as vscode from 'vscode'
import type { Snapshot } from '../../core/pr/model/snapshot.ts'

const CACHE_KEY = 'gitAtlas.pullRequests.snapshot.v1'

function isSnapshot(value: unknown): value is Snapshot {
  if (typeof value !== 'object' || value === null) return false
  const candidate = value as Partial<Record<keyof Snapshot, unknown>>
  return typeof candidate.fetchedAt === 'string' && typeof candidate.host === 'string' && Array.isArray(candidate.mine) && Array.isArray(candidate.review)
}

export function loadSnapshot(memento: vscode.Memento): Snapshot | undefined {
  const value = memento.get<unknown>(CACHE_KEY)
  return isSnapshot(value) ? value : undefined
}

export function saveSnapshot(memento: vscode.Memento, snapshot: Snapshot): Thenable<void> {
  return memento.update(CACHE_KEY, snapshot)
}

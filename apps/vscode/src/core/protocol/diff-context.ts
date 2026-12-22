import type { CompareMode } from '../model/compare.ts'
import type { FileChange } from '../model/status.ts'

// Where a changed file was listed, so the host can pick the two sides of the diff.
export type DiffContext =
  | { type: 'commit'; hash: string; parent: string | null; file: FileChange }
  | { type: 'staged'; file: FileChange }
  | { type: 'unstaged'; file: FileChange }
  | { type: 'compare'; base: string; target: string; mergeBase: string | null; mode: CompareMode; file: FileChange }

export type DiffSide = { kind: 'rev'; rev: string; path: string } | { kind: 'index'; path: string } | { kind: 'worktree'; path: string } | { kind: 'empty'; path: string }

export interface DiffTarget {
  left: DiffSide
  right: DiffSide
  title: string
}

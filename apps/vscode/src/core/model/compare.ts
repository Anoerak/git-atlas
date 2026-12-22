import type { CommitRecord } from './commit.ts'
import type { FileChange } from './status.ts'

export type CompareMode = 'tips' | 'merge-base' | 'working-tree'

export interface CompareData {
  base: string
  target: string
  mode: CompareMode
  mergeBase: string | null
  onlyInTarget: CommitRecord[]
  onlyInBase: CommitRecord[]
  targetCount: number
  baseCount: number
  files: FileChange[]
  additions: number
  deletions: number
}

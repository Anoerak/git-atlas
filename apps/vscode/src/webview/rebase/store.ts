import type { FileView } from '../../core/model/repo.ts'
import type { CommitView } from '../../core/protocol/messages.ts'
import type { RebaseCheck, RebaseOptions, RebaseSource } from '../../core/model/rebase.ts'
import type { CommitIndex, Plan } from '../../core/rebase/plan.ts'

export interface RebaseState {
  repo: string
  // What the user chose to rebase onto, as typed.
  onto: string
  source: RebaseSource | null
  // Why there is nothing to edit: git refused the base, or the commits could not be read.
  loadError: string | null
  index: CommitIndex
  // The plan the editor opened with, so Reset and "edited" have something to compare with.
  initial: Plan | null
  plan: Plan | null
  autoSquash: boolean
  selected: string | null
  check: RebaseCheck | null
  checking: boolean
  options: RebaseOptions
  running: boolean
  now: number
  // Details of commits already fetched, for the panel.
  details: Map<string, CommitView>
  // How the panel lists files: the saved choice when the page opens, then this page's own. Folded folders are by path.
  fileView: FileView
  folded: string[]
}

export const rb: RebaseState = {
  repo: '',
  onto: '',
  source: null,
  loadError: null,
  index: new Map(),
  initial: null,
  plan: null,
  autoSquash: false,
  selected: null,
  check: null,
  checking: false,
  options: { autostash: true, backup: false },
  running: false,
  now: Date.now(),
  details: new Map(),
  fileView: 'list',
  folded: [],
}

const listeners = new Set<() => void>()
let scheduled = false

export function onChange(listener: () => void): void {
  listeners.add(listener)
}

// Several patches in one tick draw once.
export function patch(next: Partial<RebaseState>): void {
  Object.assign(rb, next)
  if (scheduled) return
  scheduled = true
  queueMicrotask(() => {
    scheduled = false
    for (const listener of listeners) listener()
  })
}

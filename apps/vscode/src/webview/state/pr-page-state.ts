import type { PullPageData, PullPatchData } from '../../core/pr/view/pull-data.ts'

export type PrTab = 'conversation' | 'files' | 'checks'
export type DiffMode = 'unified' | 'split'

// The pull request whose page is open, and the tab shown.
export interface PrOpen {
  repo: string
  number: number
  tab: PrTab
}

export interface PrPageState {
  data: PullPageData | null
  loading: boolean
  patches: PullPatchData | null
  patchesLoading: boolean
  // The file shown in the Files tab.
  file: string | null
  diff: DiffMode
}

// What the details panel of a selected pull request has read: the checks, the files and the reviewers.
export interface PrDetailState {
  key: string
  data: PullPageData | null
  loading: boolean
}

export const emptyPrPage = (diff: DiffMode = 'unified'): PrPageState => ({ data: null, loading: false, patches: null, patchesLoading: false, file: null, diff })

export const prKey = (repo: string, number: number): string => `${repo}#${number}`

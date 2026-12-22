import type { GraphFilter } from './graph.ts'

export interface RepoInfo {
  id: string
  name: string
  branch: string | null
  ahead: number
  behind: number
}

export type FileView = 'list' | 'tree'

export interface Prefs {
  filter: GraphFilter
  repo: string | null
  // The refs navigator in the wide layout: true or false once the user has chosen, null while it follows the width.
  refsCollapsed: boolean | null
  // While refsCollapsed is null the navigator folds below this page width.
  refsFoldBelow: number
  // The repository to open with when VS Code starts; null opens the one used last.
  startRepo: string | null
  // How the graph is simplified; all off until the user switches them on.
  collapseRuns: boolean
  // Plain commits in a row needed before they fold into one line.
  runLength: number
  separators: boolean
  // How changed files are listed in commit details, Compare and Changes.
  fileView: FileView
}

export const DEFAULT_REFS_FOLD_BELOW = 1000
export const DEFAULT_RUN_LENGTH = 2

export const DEFAULT_PREFS: Prefs = {
  filter: { branches: 'all', remotes: true, tags: true, stashes: true, firstParent: false },
  repo: null,
  refsCollapsed: null,
  refsFoldBelow: DEFAULT_REFS_FOLD_BELOW,
  startRepo: null,
  collapseRuns: false,
  runLength: DEFAULT_RUN_LENGTH,
  separators: false,
  fileView: 'list',
}

import type { CompareMode } from '../model/compare.ts'
import type { AtlasAction } from '../protocol/actions.ts'
import type { PrAction } from '../pr/view/pr-data.ts'

export type ToolName = 'reflog' | 'health'

export type MenuCommand =
  | { type: 'run'; action: AtlasAction }
  | { type: 'compare'; base: string; target: string; mode: CompareMode }
  | { type: 'select-compare'; ref: string }
  // Opens the release notes dialog for the commits that `to` has and `from` does not.
  | { type: 'release-notes'; from: string; to: string }
  // Opens one of the repository tools, such as the reflog dialog.
  | { type: 'tool'; tool: ToolName }
  // Tells where a commit went: the branches and tags that have it.
  | { type: 'where'; hash: string }
  // Puts a commit on another branch without checking it out.
  | { type: 'pick-onto'; hash: string; target: string }
  | { type: 'move-branch'; branch: string; hash: string }
  | { type: 'pin'; hash: string; pinned: boolean }
  // Opens the interactive rebase editor for the current branch onto a commit or branch.
  | { type: 'rebase-editor'; onto: string }
  // The pull request menu: an action of the pull request code, or one of the page's own.
  | { type: 'pr-run'; action: PrAction }
  | { type: 'pr-page'; id: string }
  | { type: 'pr-graph'; id: string }
  | { type: 'pr-compare'; id: string }
  | { type: 'pr-only'; facet: 'repos' | 'authors'; value: string }
  | { type: 'copy'; text: string }

export interface MenuItem {
  label: string
  // The label cut around the branch it works on, which is drawn in bold: [before, branch, after].
  parts?: [string, string, string]
  command?: MenuCommand
  children?: MenuItem[]
  // Shortcut shown on the right.
  hint?: string
  danger?: boolean
  disabled?: boolean
  // Draws a rule above this item.
  separator?: boolean
}

export interface MenuContext {
  headName: string | null
  headHash: string | null
  // A commit chosen with "Select for compare" that is waiting for its other side.
  pendingCompare: string | null
  localBranches: string[]
}

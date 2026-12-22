import type { RefBadge } from '../../core/model/ref.ts'
import { prOfRef, prsByBranch } from '../../core/pr/view/branch-prs.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { state } from '../state/store.ts'

let memo: { source: unknown; repo: string | null; map: ReadonlyMap<string, PrRow> } | null = null

// The open pull requests of the repository on screen by branch name, worked out once per batch of data.
export function branchPrs(): ReadonlyMap<string, PrRow> {
  if (memo?.source === state.pr && memo.repo === state.repo) return memo.map
  const rows = state.pr.pr.sections.flatMap((section) => section.rows)
  memo = { source: state.pr, repo: state.repo, map: prsByBranch(rows, state.repo) }
  return memo.map
}

// The pull request a row of the graph belongs to, through its branch badges. A tag or a stash has none.
export function prOfBadges(badges: readonly RefBadge[], map: ReadonlyMap<string, PrRow> = branchPrs()): PrRow | undefined {
  for (const badge of badges) {
    if (badge.kind === 'tag' || badge.kind === 'stash') continue
    const found = prOfRef(map, badge.label, badge.kind === 'remote' ? 'remote' : badge.kind === 'head' ? 'head' : 'branch')
    if (found) return found
  }
  return undefined
}

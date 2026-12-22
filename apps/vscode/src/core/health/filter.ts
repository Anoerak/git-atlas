import type { HealthBranch } from '../model/health.ts'

export type HealthFilter = 'all' | 'merged' | 'gone' | 'stale' | 'unmerged'

export const FILTERS: { id: HealthFilter; label: string; tip: string }[] = [
  { id: 'all', label: 'All', tip: 'Every branch' },
  { id: 'merged', label: 'Merged', tip: 'Every commit is already in the main branch' },
  { id: 'gone', label: 'Gone', tip: 'The remote branch it tracked was deleted, usually after a pull request was merged' },
  { id: 'stale', label: 'Stale', tip: 'No commit for 90 days' },
  { id: 'unmerged', label: 'Unmerged', tip: 'Has commits the main branch does not have' },
]

export function matchesFilter(branch: HealthBranch, filter: HealthFilter): boolean {
  switch (filter) {
    case 'merged':
      return branch.merged
    case 'gone':
      return branch.gone
    case 'stale':
      return branch.stale
    case 'unmerged':
      return !branch.merged
    default:
      return true
  }
}

export function countFilters(branches: HealthBranch[]): Record<HealthFilter, number> {
  const counts: Record<HealthFilter, number> = { all: 0, merged: 0, gone: 0, stale: 0, unmerged: 0 }
  for (const branch of branches) for (const filter of FILTERS) if (matchesFilter(branch, filter.id)) counts[filter.id] += 1
  return counts
}

export interface HealthView {
  kind: HealthBranch['kind']
  filter: HealthFilter
  query: string
}

// The rows to show: oldest activity first, so the likely cleanups lead, and the branches that cannot be deleted last.
export function visibleBranches(branches: HealthBranch[], view: HealthView): HealthBranch[] {
  const query = view.query.trim().toLowerCase()
  return branches
    .filter((branch) => branch.kind === view.kind && matchesFilter(branch, view.filter) && (query === '' || branch.name.toLowerCase().includes(query)))
    .sort((a, b) => Number(a.protectedReason !== null) - Number(b.protectedReason !== null) || a.time - b.time || a.name.localeCompare(b.name))
}

export const isDeletable = (branch: HealthBranch): boolean => branch.protectedReason === null

// The ticked branches that are in view: a tick on a row the filter hides does not delete it.
export function tickedBranches(branches: HealthBranch[], view: HealthView, selected: string[]): HealthBranch[] {
  const ticked = new Set(selected)
  return visibleBranches(branches, view).filter((branch) => isDeletable(branch) && ticked.has(branch.fullName))
}

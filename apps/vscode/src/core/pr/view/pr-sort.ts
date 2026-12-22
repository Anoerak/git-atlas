import type { PrRow, PrSection } from './pr-page.ts'

export type PrSortKey = 'number' | 'title' | 'repo' | 'author' | 'review' | 'checks' | 'updated'
export interface PrSort {
  key: PrSortKey
  dir: 'asc' | 'desc'
}

// What the list starts with: the newest update first, as GitHub lists them.
export const DEFAULT_PR_SORT: PrSort = { key: 'updated', dir: 'desc' }

const REVIEW_ORDER: Record<string, number> = { changesRequested: 0, required: 1, none: 2, approved: 3 }
const CHECKS_ORDER: Record<string, number> = { failure: 0, pending: 1, none: 2, success: 3 }

function compare(key: PrSortKey, left: PrRow, right: PrRow): number {
  switch (key) {
    case 'number':
      return left.number - right.number
    case 'title':
      return left.title.localeCompare(right.title, undefined, { sensitivity: 'base' })
    case 'repo':
      return left.repoLabel.localeCompare(right.repoLabel, undefined, { sensitivity: 'base' })
    case 'author':
      return left.author.localeCompare(right.author, undefined, { sensitivity: 'base' })
    case 'review':
      return (REVIEW_ORDER[left.review] ?? 9) - (REVIEW_ORDER[right.review] ?? 9)
    case 'checks':
      return (CHECKS_ORDER[left.checks] ?? 9) - (CHECKS_ORDER[right.checks] ?? 9)
    case 'updated':
      return Date.parse(left.updatedAt) - Date.parse(right.updatedAt)
  }
}

// Each section keeps its place; its rows are ordered.
export function sortSections(sections: readonly PrSection[], sort: PrSort): PrSection[] {
  const sign = sort.dir === 'asc' ? 1 : -1
  return sections.map((section) => ({ ...section, rows: [...section.rows].sort((a, b) => sign * compare(sort.key, a, b) || b.number - a.number) }))
}

// A click on a column: the same column flips, another one starts ascending (the newest first for the update time).
export function nextSort(current: PrSort, key: PrSortKey): PrSort {
  if (current.key === key) return { key, dir: current.dir === 'asc' ? 'desc' : 'asc' }
  return { key, dir: key === 'updated' ? 'desc' : 'asc' }
}

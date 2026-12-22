import type { PrRow, PrSection } from './pr-page.ts'

// The groups of the navigation: what a click on one of them shows.
export type PrScope = 'need' | 'mine' | 'drafts' | 'all'

export const PR_SCOPES: readonly PrScope[] = ['need', 'mine', 'drafts', 'all']

const MINE: ReadonlySet<string> = new Set(['mine', 'waiting', 'old'])

function keeps(scope: PrScope, section: PrSection, row: PrRow): boolean {
  if (scope === 'all') return true
  if (scope === 'drafts') return section.id === 'drafts'
  if (scope === 'mine') return MINE.has(section.id)
  return section.id === 'review' || (MINE.has(section.id) && row.needsAttention)
}

// The rows of a scope under the same section titles. A section that ends up empty is left out.
export function applyScope(sections: readonly PrSection[], scope: PrScope): PrSection[] {
  return sections.map((section) => ({ ...section, rows: section.rows.filter((row) => keeps(scope, section, row)) })).filter((section) => section.rows.length > 0)
}

// Rows whose title, repository, number or author contains the text; every word has to match.
export function matchesText(row: PrRow, text: string): boolean {
  const words = text.toLowerCase().split(/\s+/).filter(Boolean)
  if (words.length === 0) return true
  const haystack = `${row.title} ${row.repo} #${row.number} ${row.author} ${row.branch}`.toLowerCase()
  return words.every((word) => haystack.includes(word))
}

export function filterText(sections: readonly PrSection[], text: string): PrSection[] {
  if (text.trim() === '') return [...sections]
  return sections.map((section) => ({ ...section, rows: section.rows.filter((row) => matchesText(row, text)) })).filter((section) => section.rows.length > 0)
}

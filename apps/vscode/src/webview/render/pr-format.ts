import { PR_STATE_TEXT } from '../../core/pr/format/pr-state.ts'
import { checksText } from '../../core/pr/format/pr-view-text.ts'
import type { InboxItem } from '../../core/pr/view/inbox-page.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'

export const stateIcon = (row: PrRow): string => (row.state === 'draft' ? 'pr-draft' : 'pr')

const CHECK_ICON: Record<string, string> = { success: 'ok', failure: 'fail', pending: 'spinner', none: 'queued' }
export const checksIcon = (row: PrRow): string => CHECK_ICON[row.checks] ?? 'queued'

const REVIEW_SHORT: Record<string, string> = { approved: 'Approved', changesRequested: 'Changes', required: 'Review', none: '' }
export const reviewShort = (row: PrRow): string => REVIEW_SHORT[row.review] ?? ''

// "11/12" when GitHub told how many checks ran; nothing when the pull request has none.
export function checksCount(row: PrRow): string {
  const counts = row.checkCounts
  if (!counts) return ''
  const total = counts.passed + counts.failed + counts.pending
  return total === 0 ? '' : `${counts.passed}/${total}`
}

export function checksDetail(row: PrRow): string {
  const counts = row.checkCounts
  if (!counts) return checksText(row.checks)
  const parts = [counts.passed > 0 ? `${counts.passed} passed` : '', counts.failed > 0 ? `${counts.failed} failed` : '', counts.pending > 0 ? `${counts.pending} running` : '']
  return parts.filter(Boolean).join(', ') || checksText(row.checks)
}

export const stateText = (row: PrRow): string => PR_STATE_TEXT[row.state]
export const conflicts = (row: PrRow): boolean => row.mergeable === 'conflicting'

// The small print after a title: what is wrong with the pull request, if anything.
export const rowNote = (row: PrRow): string => (conflicts(row) ? 'conflicts' : '')

const KIND_ICON: Record<string, string> = { pr: 'pr', issue: 'issue', ci: 'run', release: 'tag', other: 'bell' }
export const kindIcon = (item: InboxItem): string => KIND_ICON[item.kind] ?? 'bell'

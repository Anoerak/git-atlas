import { checksText, reviewText } from '../format/pr-view-text.ts'
import type { PullRequest } from './pull-request.ts'

export const CHECKS_VALUES = ['failure', 'pending', 'success', 'none'] as const
export const REVIEW_VALUES = ['changesRequested', 'required', 'approved', 'none'] as const

// What the user chose to see in the pull request pane. An empty list means "do not filter on this".
export interface PrView {
  attentionOnly: boolean
  checks: string[]
  reviews: string[]
  repos: string[]
  authors: string[]
}

export const DEFAULT_PR_VIEW: PrView = { attentionOnly: false, checks: [], reviews: [], repos: [], authors: [] }

function readStrings(value: unknown, allowed?: readonly string[]): string[] {
  if (!Array.isArray(value)) return []
  const strings = value.filter((item): item is string => typeof item === 'string' && item !== '' && (!allowed || allowed.includes(item)))
  return [...new Set(strings)]
}

// Reads what was saved earlier, which may be missing, old or damaged.
export function normalizePrView(raw: unknown): PrView {
  const record = typeof raw === 'object' && raw !== null ? (raw as Record<string, unknown>) : {}
  return {
    attentionOnly: record.attentionOnly === true,
    checks: readStrings(record.checks, CHECKS_VALUES),
    reviews: readStrings(record.reviews, REVIEW_VALUES),
    repos: readStrings(record.repos),
    authors: readStrings(record.authors),
  }
}

export function isPrFiltering(view: PrView): boolean {
  return view.attentionOnly || view.checks.length > 0 || view.reviews.length > 0 || view.repos.length > 0 || view.authors.length > 0
}

// Something the author or a reviewer has to act on: a red build, a reviewer's change request or a merge conflict.
export function needsAttention(pr: PullRequest): boolean {
  return pr.checks === 'failure' || pr.review === 'changesRequested' || pr.mergeable === 'conflicting'
}

// Within one kind of filter any value matches; across kinds all of them must.
export function matchesPrView(pr: PullRequest, view: PrView): boolean {
  const matches = (values: readonly string[], value: string): boolean => values.length === 0 || values.includes(value)
  return (
    (!view.attentionOnly || needsAttention(pr)) &&
    matches(view.checks, pr.checks) &&
    matches(view.reviews, pr.review) &&
    matches(view.repos, pr.repo) &&
    matches(view.authors, pr.author)
  )
}

function summarize(values: readonly string[], plural: string, name: (value: string) => string): string {
  return values.length <= 2 ? values.map(name).join(', ') : `${values.length} ${plural}`
}

// One short line for the pane header, such as "Needs attention · checks failing".
export function describePrView(view: PrView): string | undefined {
  const parts = [
    view.attentionOnly ? 'Needs attention' : '',
    view.checks.length > 0 ? summarize(view.checks, 'check states', checksText) : '',
    view.reviews.length > 0 ? summarize(view.reviews, 'review states', reviewText) : '',
    view.repos.length > 0 ? summarize(view.repos, 'repositories', (repo) => repo.split('/').pop() ?? repo) : '',
    view.authors.length > 0 ? summarize(view.authors, 'authors', (author) => author) : '',
  ].filter(Boolean)
  return parts.length > 0 ? parts.join(' · ') : undefined
}

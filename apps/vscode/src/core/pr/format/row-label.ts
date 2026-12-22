import type { ChecksState, PullRequest } from '../model/pull-request.ts'
import type { SectionId, ShowAuthor } from '../model/settings.ts'
import { formatAge } from './age.ts'

const SEPARATOR = ' · '

const CHECKS_WORDS: Partial<Record<ChecksState, string>> = {
  failure: 'checks failing',
  pending: 'checks running',
}

export function buildRowLabel(pr: PullRequest): string {
  return `#${pr.number} ${pr.title}`
}

export function shouldShowAuthor(mode: ShowAuthor, section: SectionId): boolean {
  return mode === 'always' || (mode === 'review' && section === 'review')
}

// The icon says where the pull request is in its life. The text says what is wrong with it, and comes first
// because a narrow sidebar cuts the end of the line: failing or running checks and merge conflicts.
export function buildRowDescription(pr: PullRequest, includeAuthor: boolean, now: Date): string {
  const parts = [CHECKS_WORDS[pr.checks] ?? '', pr.mergeable === 'conflicting' ? 'conflicts' : '', includeAuthor ? pr.author : '', formatAge(pr.updatedAt, now)]
  return parts.filter(Boolean).join(SEPARATOR)
}

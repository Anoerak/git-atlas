import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'

export const NOW = new Date('2026-11-18T10:00:00Z')

export function hoursAgo(hours: number): string {
  return new Date(NOW.getTime() - hours * 3_600_000).toISOString()
}

export function daysAgo(days: number): string {
  return hoursAgo(days * 24)
}

export function makePr(overrides: Partial<PullRequest> = {}): PullRequest {
  const number = overrides.number ?? 1
  const repo = overrides.repo ?? 'acme/app'
  return {
    number,
    title: 'Add thing',
    url: `https://example.ghe.com/${repo}/pull/${number}`,
    repo,
    isDraft: false,
    createdAt: daysAgo(5),
    updatedAt: hoursAgo(2),
    author: 'sam',
    authorIsBot: false,
    branch: 'feature/thing',
    isCrossRepository: false,
    labels: [],
    mergeable: 'mergeable',
    checks: 'success',
    checkCounts: undefined,
    review: 'none',
    hasPendingReviewRequests: false,
    ...overrides,
  }
}

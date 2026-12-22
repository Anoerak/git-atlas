import { emptyPrData } from '../../src/core/pr/view/empty-data.ts'
import type { PrData } from '../../src/core/pr/view/pr-data.ts'
import type { PullRequests } from '../../src/host/pr/pull-requests.ts'

// Stands in for the pull request hub where a test only needs the host services to be complete.
export function fakePull(data: PrData = emptyPrData(new Date('2026-12-22T10:00:00Z'))): PullRequests {
  const noop = () => undefined
  return { data: () => data, views: { set: noop }, notifications: { setView: noop } } as unknown as PullRequests
}

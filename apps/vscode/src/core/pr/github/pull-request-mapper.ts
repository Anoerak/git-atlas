import type { CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState } from '../model/pull-request.ts'
import { asArray, asNumber, asRecord, asString } from './json.ts'
import type { JsonRecord } from './json.ts'

const CHECKS_BY_ROLLUP: Record<string, ChecksState> = {
  SUCCESS: 'success',
  FAILURE: 'failure',
  ERROR: 'failure',
  PENDING: 'pending',
  EXPECTED: 'pending',
}

const REVIEW_BY_DECISION: Record<string, ReviewState> = {
  APPROVED: 'approved',
  CHANGES_REQUESTED: 'changesRequested',
  REVIEW_REQUIRED: 'required',
}

const MERGEABLE_BY_STATE: Record<string, MergeableState> = {
  MERGEABLE: 'mergeable',
  CONFLICTING: 'conflicting',
}

const PASSED_STATES = new Set(['SUCCESS', 'NEUTRAL', 'SKIPPED'])
const PENDING_STATES = new Set(['PENDING', 'QUEUED', 'IN_PROGRESS', 'WAITING', 'EXPECTED', 'STALE'])
const FAILED_STATES = new Set(['FAILURE', 'ERROR', 'TIMED_OUT', 'CANCELLED', 'ACTION_REQUIRED', 'STARTUP_FAILURE'])

function countChecks(contexts: JsonRecord | undefined): CheckCounts | undefined {
  if (!contexts) return undefined
  const counts: CheckCounts = { passed: 0, failed: 0, pending: 0 }
  const entries = [...asArray(contexts.checkRunCountsByState), ...asArray(contexts.statusContextCountsByState)]
  for (const entry of entries) {
    const record = asRecord(entry)
    const state = asString(record?.state) ?? ''
    const count = asNumber(record?.count) ?? 0
    if (PASSED_STATES.has(state)) counts.passed += count
    else if (FAILED_STATES.has(state)) counts.failed += count
    else if (PENDING_STATES.has(state)) counts.pending += count
  }
  return counts
}

function readRollup(node: JsonRecord): JsonRecord | undefined {
  const lastCommit = asRecord(asArray(asRecord(node.commits)?.nodes)[0])
  return asRecord(asRecord(lastCommit?.commit)?.statusCheckRollup)
}

function readLabels(node: JsonRecord): string[] {
  return asArray(asRecord(node.labels)?.nodes)
    .map((label) => asString(asRecord(label)?.name))
    .filter((name): name is string => name !== undefined)
}

export function mapSearchNode(node: unknown): PullRequest | undefined {
  const pr = asRecord(node)
  if (!pr || pr.__typename !== 'PullRequest') return undefined

  const number = asNumber(pr.number)
  const url = asString(pr.url)
  const updatedAt = asString(pr.updatedAt)
  const repo = asString(asRecord(pr.repository)?.nameWithOwner)
  if (number === undefined || !url || !updatedAt || !repo) return undefined

  const rollup = readRollup(pr)
  const author = asRecord(pr.author)
  return {
    number,
    url,
    repo,
    title: asString(pr.title) ?? '',
    isDraft: pr.isDraft === true,
    createdAt: asString(pr.createdAt) ?? updatedAt,
    updatedAt,
    author: asString(author?.login) ?? 'ghost',
    authorIsBot: asString(author?.__typename) === 'Bot',
    branch: asString(pr.headRefName) ?? '',
    isCrossRepository: pr.isCrossRepository === true,
    labels: readLabels(pr),
    mergeable: MERGEABLE_BY_STATE[asString(pr.mergeable) ?? ''] ?? 'unknown',
    checks: CHECKS_BY_ROLLUP[asString(rollup?.state) ?? ''] ?? 'none',
    checkCounts: countChecks(asRecord(rollup?.contexts)),
    review: REVIEW_BY_DECISION[asString(pr.reviewDecision) ?? ''] ?? 'none',
    hasPendingReviewRequests: (asNumber(asRecord(pr.reviewRequests)?.totalCount) ?? 0) > 0,
  }
}

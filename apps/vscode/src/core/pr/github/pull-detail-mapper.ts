import type { ReviewState, MergeableState } from '../model/pull-request.ts'
import type { PullComment, PullConversation, PullLabel, PullReview, ReviewThread, ReviewVerdict } from '../model/pull-conversation.ts'
import type { ChangedFile, CheckItem, CheckStatus, FileStatus, PullDetail, PullState, Reviewer, ReviewerState } from '../model/pull-detail.ts'
import { asArray, asNumber, asRecord, asString } from './json.ts'
import type { JsonRecord } from './json.ts'

const nodesOf = (value: unknown): JsonRecord[] => asArray(asRecord(value)?.nodes).map(asRecord).filter((node): node is JsonRecord => node !== undefined)

const STATE: Record<string, PullState> = { MERGED: 'merged', CLOSED: 'closed' }
const REVIEW: Record<string, ReviewState> = { APPROVED: 'approved', CHANGES_REQUESTED: 'changesRequested', REVIEW_REQUIRED: 'required' }
const MERGEABLE: Record<string, MergeableState> = { MERGEABLE: 'mergeable', CONFLICTING: 'conflicting' }
const FILE_STATUS: Record<string, FileStatus> = { ADDED: 'A', DELETED: 'D', RENAMED: 'R', COPIED: 'C', CHANGED: 'T' }
const PASSED_CONCLUSIONS = new Set(['SUCCESS', 'NEUTRAL', 'SKIPPED'])
const REVIEWER_STATE: Record<string, ReviewerState> = {
  APPROVED: 'approved',
  CHANGES_REQUESTED: 'changesRequested',
  COMMENTED: 'commented',
  DISMISSED: 'dismissed',
}
const VERDICT: Record<string, ReviewVerdict> = {
  APPROVED: 'approved',
  CHANGES_REQUESTED: 'changesRequested',
  DISMISSED: 'dismissed',
  PENDING: 'pending',
}
const ASSOCIATION: Record<string, string> = { OWNER: 'Owner', MEMBER: 'Member', COLLABORATOR: 'Collaborator', CONTRIBUTOR: 'Contributor' }
const GHOST = 'ghost'

function mapFile(node: JsonRecord): ChangedFile | undefined {
  const path = asString(node.path)
  if (!path) return undefined
  return { path, status: FILE_STATUS[asString(node.changeType) ?? ''] ?? 'M', additions: asNumber(node.additions) ?? 0, deletions: asNumber(node.deletions) ?? 0 }
}

export function mapChangedFiles(files: unknown): ChangedFile[] {
  return nodesOf(files).map(mapFile).filter((file): file is ChangedFile => file !== undefined)
}

function mapCheck(node: JsonRecord): CheckItem | undefined {
  if (node.__typename === 'CheckRun') {
    const name = asString(node.name)
    if (!name) return undefined
    const status = asString(node.status)
    const checkStatus: CheckStatus = status === 'COMPLETED' ? (PASSED_CONCLUSIONS.has(asString(node.conclusion) ?? '') ? 'passed' : 'failed') : status === 'IN_PROGRESS' ? 'running' : 'queued'
    return { name, status: checkStatus, startedAt: asString(node.startedAt), completedAt: asString(node.completedAt), url: asString(node.detailsUrl) }
  }
  if (node.__typename === 'StatusContext') {
    const name = asString(node.context)
    if (!name) return undefined
    const state = asString(node.state)
    const checkStatus: CheckStatus = state === 'SUCCESS' ? 'passed' : state === 'FAILURE' || state === 'ERROR' ? 'failed' : 'running'
    return { name, status: checkStatus, startedAt: asString(node.createdAt), completedAt: undefined, url: asString(node.targetUrl) }
  }
  return undefined
}

// People asked to review come first (they are still being waited for), then the ones who already did.
function mapReviewers(node: JsonRecord): Reviewer[] {
  const found = new Map<string, Reviewer>()
  for (const request of nodesOf(node.reviewRequests)) {
    const who = asRecord(request.requestedReviewer)
    const login = asString(who?.login) ?? asString(who?.name)
    // A reviewer GitHub does not show to this user arrives as null.
    if (!login) continue
    found.set(login, { login, label: asString(who?.name) || login, state: 'requested' })
  }
  for (const review of nodesOf(node.latestReviews)) {
    const login = asString(asRecord(review.author)?.login)
    const state = REVIEWER_STATE[asString(review.state) ?? '']
    if (login && state && !found.has(login)) found.set(login, { login, label: login, state })
  }
  return [...found.values()]
}

export function mapPullDetail(node: unknown, repo: string): PullDetail | undefined {
  const pr = asRecord(node)
  const number = asNumber(pr?.number)
  const url = asString(pr?.url)
  if (!pr || number === undefined || !url) return undefined
  const rollup = asRecord(asRecord(asRecord(nodesOf(pr.commits)[0]?.commit))?.statusCheckRollup)
  return {
    repo,
    number,
    title: asString(pr.title) ?? '',
    url,
    state: STATE[asString(pr.state) ?? ''] ?? 'open',
    isDraft: pr.isDraft === true,
    author: asString(asRecord(pr.author)?.login) ?? GHOST,
    createdAt: asString(pr.createdAt) ?? '',
    updatedAt: asString(pr.updatedAt) ?? '',
    branch: asString(pr.headRefName) ?? '',
    base: asString(pr.baseRefName) ?? '',
    additions: asNumber(pr.additions) ?? 0,
    deletions: asNumber(pr.deletions) ?? 0,
    changedFiles: asNumber(pr.changedFiles) ?? 0,
    review: REVIEW[asString(pr.reviewDecision) ?? ''] ?? 'none',
    mergeable: MERGEABLE[asString(pr.mergeable) ?? ''] ?? 'unknown',
    reviewers: mapReviewers(pr),
    checks: nodesOf(rollup?.contexts).map(mapCheck).filter((check): check is CheckItem => check !== undefined),
    files: mapChangedFiles(pr.files),
  }
}

function mapComment(node: JsonRecord): PullComment | undefined {
  const id = asString(node.id)
  if (!id) return undefined
  const author = asRecord(node.author)
  return {
    id,
    author: asString(author?.login) ?? GHOST,
    avatarUrl: asString(author?.avatarUrl) ?? '',
    association: ASSOCIATION[asString(node.authorAssociation) ?? ''] ?? '',
    createdAt: asString(node.createdAt) ?? '',
    html: asString(node.bodyHTML) ?? '',
    url: asString(node.url) ?? '',
    diffHunk: asString(node.diffHunk) ?? '',
    reviewId: asString(asRecord(node.pullRequestReview)?.id) ?? '',
  }
}

function mapReview(node: JsonRecord): PullReview | undefined {
  const id = asString(node.id)
  if (!id) return undefined
  const author = asRecord(node.author)
  return {
    id,
    author: asString(author?.login) ?? GHOST,
    avatarUrl: asString(author?.avatarUrl) ?? '',
    verdict: VERDICT[asString(node.state) ?? ''] ?? 'commented',
    submittedAt: asString(node.submittedAt) ?? '',
    html: asString(node.bodyHTML) ?? '',
    url: asString(node.url) ?? '',
  }
}

function mapThread(node: JsonRecord): ReviewThread | undefined {
  const id = asString(node.id)
  if (!id) return undefined
  return {
    id,
    path: asString(node.path) ?? '',
    // GitHub leaves the line out of a thread whose code has changed since.
    line: asNumber(node.line),
    isResolved: node.isResolved === true,
    isOutdated: node.isOutdated === true,
    comments: nodesOf(node.comments).map(mapComment).filter((comment): comment is PullComment => comment !== undefined),
  }
}

// GitHub only lets a colour through that is six hex digits, so the page can use it in a style.
function mapLabel(node: JsonRecord): PullLabel | undefined {
  const name = asString(node.name)
  if (!name) return undefined
  const color = asString(node.color) ?? ''
  return { name, color: /^[0-9a-fA-F]{6}$/.test(color) ? color : '' }
}

const total = (value: unknown): number => asNumber(asRecord(value)?.totalCount) ?? 0

export function mapPullConversation(node: unknown, repo: string): PullConversation | undefined {
  const pr = asRecord(node)
  const number = asNumber(pr?.number)
  if (!pr || number === undefined) return undefined
  const author = asRecord(pr.author)
  return {
    repo,
    number,
    title: asString(pr.title) ?? '',
    url: asString(pr.url) ?? '',
    state: STATE[asString(pr.state) ?? ''] ?? 'open',
    isDraft: pr.isDraft === true,
    author: asString(author?.login) ?? GHOST,
    avatarUrl: asString(author?.avatarUrl) ?? '',
    createdAt: asString(pr.createdAt) ?? '',
    mergedAt: asString(pr.mergedAt),
    closedAt: asString(pr.closedAt),
    mergedBy: asString(asRecord(pr.mergedBy)?.login),
    branch: asString(pr.headRefName) ?? '',
    base: asString(pr.baseRefName) ?? '',
    commitCount: total(pr.commitCount),
    commitHashes: nodesOf(pr.firstCommits).map((node) => asString(asRecord(node.commit)?.abbreviatedOid)).filter((hash): hash is string => hash !== undefined),
    descriptionHtml: asString(pr.bodyHTML) ?? '',
    labels: nodesOf(pr.labels).map(mapLabel).filter((label): label is PullLabel => label !== undefined),
    assignees: nodesOf(pr.assignees).map((assignee) => asString(assignee.login)).filter((login): login is string => login !== undefined),
    mergeStatus: asString(pr.mergeStateStatus) ?? 'UNKNOWN',
    comments: nodesOf(pr.comments).map(mapComment).filter((comment): comment is PullComment => comment !== undefined),
    commentCount: total(pr.comments),
    reviews: nodesOf(pr.reviews).map(mapReview).filter((review): review is PullReview => review !== undefined),
    reviewCount: total(pr.reviews),
    threads: nodesOf(pr.reviewThreads).map(mapThread).filter((thread): thread is ReviewThread => thread !== undefined),
    threadCount: total(pr.reviewThreads),
  }
}

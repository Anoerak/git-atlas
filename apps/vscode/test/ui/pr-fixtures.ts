// What GitHub would answer for the pull requests of the harness, in its own shape, so the real mappers read it.
import { mapFilePatch } from '../../src/core/pr/github/fetch-pull-detail.ts'
import { mapPullConversation, mapPullDetail } from '../../src/core/pr/github/pull-detail-mapper.ts'
import type { PullPageData, PullParts, PullPatchData } from '../../src/core/pr/view/pull-data.ts'
import { FILES_421, FILES_OTHER } from './pr-fixture-diffs.ts'

const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString()
const avatar = (login: string) => ({ login, avatarUrl: `https://avatars.example.invalid/${login}` })

const DESCRIPTION =
  '<p>Replaces the fixed-window counter with a sliding window, so a burst at the window boundary no longer lets through twice the quota.</p><h3>What changed</h3><ul><li><code>SlidingWindowLimiter</code> with per-key quotas read from <code>config.rateLimit.keys</code></li><li>Redis token bucket as the shared store, an in-memory store for tests</li><li><code>Retry-After</code> and <code>X-RateLimit-Reset</code> on every 429</li></ul>'

const FILE_NODES_421 = FILES_421.map((file) => ({ path: file.filename, additions: file.additions, deletions: file.deletions, changeType: file.status === 'added' ? 'ADDED' : 'MODIFIED' }))

function check(name: string, state: 'done' | 'running' | 'queued', seconds: number) {
  const started = ago(5)
  if (state === 'queued') return { __typename: 'CheckRun', name, status: 'QUEUED', detailsUrl: `https://github.com/lumen-labs/harbor-api/runs/${name}` }
  if (state === 'running') return { __typename: 'CheckRun', name, status: 'IN_PROGRESS', startedAt: ago(seconds / 60), detailsUrl: `https://github.com/lumen-labs/harbor-api/runs/${name}` }
  return { __typename: 'CheckRun', name, status: 'COMPLETED', conclusion: 'SUCCESS', startedAt: started, completedAt: new Date(Date.parse(started) + seconds * 1000).toISOString(), detailsUrl: `https://github.com/lumen-labs/harbor-api/runs/${name}` }
}

function detailNode(number: number, title: string, branch: string, files: unknown[], contexts: unknown[], over: Record<string, unknown> = {}) {
  return {
    number, title, url: `https://github.com/lumen-labs/harbor-api/pull/${number}`, state: 'OPEN', isDraft: false, createdAt: ago(130), updatedAt: ago(2), headRefName: branch, baseRefName: 'main',
    additions: 723, deletions: 5, changedFiles: files.length, reviewDecision: 'REVIEW_REQUIRED', mergeable: 'CONFLICTING', author: { login: 'mira' },
    files: { nodes: files, pageInfo: { hasNextPage: false, endCursor: null } },
    reviewRequests: { nodes: [{ requestedReviewer: { __typename: 'User', login: 'priya', name: 'Priya Nair' } }, { requestedReviewer: { __typename: 'User', login: 'devon', name: 'Devon Tran' } }] },
    latestReviews: { nodes: [] },
    commits: { nodes: [{ commit: { statusCheckRollup: { contexts: { nodes: contexts } } } }] },
    ...over,
  }
}

function comment(id: string, login: string, minutes: number, html: string, association = 'MEMBER', hunk = '', review?: string) {
  return { id, bodyHTML: html, createdAt: ago(minutes), url: `https://github.com/lumen-labs/harbor-api/pull/421#${id}`, authorAssociation: association, diffHunk: hunk, pullRequestReview: review ? { id: review } : null, author: avatar(login) }
}

const HUNK = '@@ -15,2 +15,4 @@\n   res.setHeader(HEADER_LIMIT, String(result.limit))\n   res.setHeader(HEADER_REMAINING, String(result.remaining))\n+  res.setHeader(HEADER_RESET, String(Math.floor(result.resetMs / 1000)))\n+'

function conversationNode(number: number, title: string, branch: string, body: string, comments: unknown[], threads: unknown[], reviews: unknown[]) {
  return {
    number, title, url: `https://github.com/lumen-labs/harbor-api/pull/${number}`, state: 'OPEN', isDraft: false, createdAt: ago(130), mergedAt: null, closedAt: null, headRefName: branch, baseRefName: 'main',
    mergeStateStatus: 'DIRTY', bodyHTML: body, author: avatar('mira'), mergedBy: null, commitCount: { totalCount: 6 },
    firstCommits: { nodes: ['5d08b92', '9be7d04', '3f9a2c1'].map((abbreviatedOid) => ({ commit: { abbreviatedOid } })) },
    labels: { nodes: [{ name: 'rate-limit', color: '1f6feb' }, { name: 'needs-docs-review', color: 'd29922' }] },
    assignees: { nodes: [{ login: 'mira' }] },
    comments: { totalCount: comments.length, nodes: comments }, reviews: { totalCount: reviews.length, nodes: reviews }, reviewThreads: { totalCount: threads.length, nodes: threads },
  }
}

const THREAD_421 = {
  id: 't1', isResolved: false, isOutdated: false, path: 'src/middleware/rate-limit-headers.ts', line: 17,
  comments: { nodes: [
    comment('r1c1', 'priya', 60, '<p>Reset is an epoch timestamp here but Retry-After is a number of seconds. Worth a line in the docs so clients do not mix them up.</p>', 'MEMBER', HUNK, 'rv1'),
    comment('r1c2', 'mira', 45, '<p>Agreed, I am adding a note to <code>docs/api/rate-limits.md</code>.</p>', 'MEMBER', HUNK, 'rv1'),
  ] },
}

// Text a stranger could write on a public pull request: none of it may reach the page.
const HOSTILE =
  '<p>Looks fine <script>window.__pwned = 1</script><img src="https://x.example.invalid/a.png" onerror="window.__pwned = 2"> <a href="javascript:window.__pwned = 3">click</a> <a href="https://github.com/lumen-labs/harbor-api/issues/1" onclick="window.__pwned = 4" style="color:red">safe link</a></p><iframe src="https://evil.example.invalid"></iframe><form action="https://evil.example.invalid"><input type="text" name="pw"><button>Send</button></form><svg onload="window.__pwned = 5"><circle/></svg><p style="position:fixed">styled</p>'

export function pageFixture(repo: string, number: number, parts: PullParts): PullPageData {
  // One repository answers as if the sign-in had expired, to look at the failed state.
  if (repo.endsWith('/pixel-forge')) {
    const reason = 'GitHub sign-in is missing or expired. Run "Git Atlas: Sign In to GitHub".'
    return { detail: null, conversation: null, detailError: reason, conversationError: parts === 'both' ? reason : null }
  }
  const rich = repo === 'lumen-labs/harbor-api' && number === 421
  const hostile = repo === 'lumen-labs/harbor-api' && number === 426
  const contexts = rich
    ? [check('build', 'done', 72), check('lint', 'done', 38), check('unit tests', 'running', 130), check('e2e', 'queued', 0), check('security scan', 'queued', 0)]
    : [check('build', 'done', 60)]
  const title = rich ? 'Add sliding-window rate limiter with per-key quotas' : `Pull request ${number}`
  const files = rich ? FILE_NODES_421 : FILES_OTHER.map((file) => ({ path: file.filename, additions: file.additions, deletions: file.deletions, changeType: 'MODIFIED' }))
  const detail = mapPullDetail(detailNode(number, title, rich ? 'feature/rate-limiter' : 'fix/other', files, contexts), repo) ?? null
  if (parts === 'detail') return { detail, conversation: null, detailError: null, conversationError: null }
  const comments = rich
    ? [comment('c1', 'devon', 118, '<p>Can you rebase onto main? <code>openapi/harbor.yaml</code> conflicts after #418.</p>')]
    : hostile ? [comment('c9', 'octo-bot', 30, HOSTILE, 'NONE')] : []
  const reviews = rich ? [{ id: 'rv1', state: 'COMMENTED', bodyHTML: '', submittedAt: ago(60), url: '', author: avatar('priya') }] : []
  const conversation = mapPullConversation(conversationNode(number, title, rich ? 'feature/rate-limiter' : 'fix/other', rich ? DESCRIPTION : '<p>Short description.</p>', comments, rich ? [THREAD_421] : [], reviews), repo) ?? null
  return { detail, conversation, detailError: null, conversationError: null }
}

export function patchFixture(repo: string, number: number): PullPatchData {
  if (repo.endsWith('/pixel-forge')) return { files: [], error: 'GitHub sign-in is missing or expired. Run "Git Atlas: Sign In to GitHub".' }
  const rich = repo === 'lumen-labs/harbor-api' && number === 421
  return { files: (rich ? FILES_421 : FILES_OTHER).map(mapFilePatch).filter((file): file is NonNullable<typeof file> => file !== undefined), error: null }
}

// node mock-github-writes.mts [port]
// The stand-in server of apps/macos/tools with the writes to a pull request added: comments, title and description, labels, reviewers,
// reviews, merge, close, draft, auto-merge and the threads of a review. It starts that server on a port of its own and hands it every
// request it does not answer, so the lists, the inbox and the sign-in are the same. What it keeps is in memory. Every write is recorded
// at GET /__mock/writes (method, path, body; no token).
//   MOCK_PERMISSION=READ|TRIAGE|WRITE|ADMIN   what the viewer may do (default WRITE)
//   MOCK_ADMIN=1                              the viewer may merge past a blocked branch
//   MOCK_FAIL=comment|merge|edit|labels|resolve   makes that write answer with a refusal
//   MOCK_LOCKED_HEAD=1                        a merge that names the head is told the head moved
//   MOCK_TRACE=1                              prints each request (method, path, whether a token came) on stdout
import { spawn } from 'node:child_process'
import { createServer } from 'node:http'
import { resolve } from 'node:path'

const TOKEN = 'mock-token'
const ME = 'mira-k'
const HEAD = 'abcdef0123456789abcdef0123456789abcdef01'
const REPO_LABELS = [
  { name: 'bug', color: 'd73a4a', description: 'Something is broken' },
  { name: 'ui', color: '1d76db', description: 'Interface' },
  { name: 'docs', color: '0075ca', description: 'Documentation' },
  { name: 'needs review', color: 'fbca04', description: '' },
  { name: 'perf', color: 'a2eeef', description: 'Speed and memory' },
]
const permission = process.env.MOCK_PERMISSION ?? 'WRITE'
const admin = process.env.MOCK_ADMIN === '1'
const fail = process.env.MOCK_FAIL ?? ''

const upstreamScript = resolve(import.meta.dirname, '../../macos/tools/mock-github.mts')
const child = spawn(process.execPath, ['--disable-warning=ExperimentalWarning', '--disable-warning=MODULE_TYPELESS_PACKAGE_JSON', upstreamScript, '0'], { stdio: ['ignore', 'pipe', 'inherit'] })
const upstream: string = await new Promise((done, failed) => {
  let text = ''
  child.stdout.on('data', (chunk) => {
    text += String(chunk)
    const found = /listening (http:\/\/127\.0\.0\.1:\d+)/.exec(text)
    if (found) done(found[1] as string)
  })
  child.on('exit', () => failed(new Error('the macOS stand-in ended')))
})
process.on('exit', () => child.kill())
process.on('SIGTERM', () => process.exit(0))

type Json = Record<string, any>
type Pull = {
  title?: string
  body?: string
  prState?: 'OPEN' | 'CLOSED' | 'MERGED'
  draft?: boolean
  labels?: string[]
  reviewers: string[]
  comments: Json[]
  autoMerge: string | null
  reviews: Json[]
}
// The threads of a review have ids of their own across all pull requests.
const resolved = new Map<string, boolean>()
const replies = new Map<string, Json[]>()
const pulls = new Map<string, Pull>()
const writes: { method: string; path: string; body: unknown }[] = []
const pullOf = (key: string): Pull => {
  let pull = pulls.get(key)
  if (!pull) pulls.set(key, (pull = { reviewers: ['priya-n'], comments: [], autoMerge: null, reviews: [] }))
  return pull
}
const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const html = (text: string) => text.split(/\n{2,}/).map((part) => `<p>${escape(part).replace(/\n/g, '<br>')}</p>`).join('')
const now = () => new Date().toISOString()
let counter = 9000
const person = { login: ME, avatarUrl: '' }

const send = (res: import('node:http').ServerResponse, status: number, body?: unknown) => {
  res.writeHead(status, { 'content-type': 'application/json' })
  res.end(body === undefined ? undefined : JSON.stringify(body))
}

async function pass(req: import('node:http').IncomingMessage, raw: string): Promise<{ status: number; headers: Headers; text: string }> {
  const headers: Record<string, string> = {}
  for (const [name, value] of Object.entries(req.headers)) if (typeof value === 'string' && name !== 'host' && name !== 'content-length') headers[name] = value
  const answer = await fetch(upstream + (req.url ?? '/'), { method: req.method, headers, body: req.method === 'GET' || req.method === 'HEAD' ? undefined : raw })
  return { status: answer.status, headers: answer.headers, text: await answer.text() }
}

function overlay(key: string, node: Json): Json {
  const pull = pullOf(key)
  const out = structuredClone(node)
  if (pull.title) out.title = pull.title
  if (pull.body !== undefined) out.bodyHTML = html(pull.body)
  if (pull.prState) out.state = pull.prState
  if (pull.prState === 'MERGED') Object.assign(out, { mergedAt: now(), mergedBy: { login: ME }, mergeStateStatus: 'CLEAN' })
  if (pull.prState === 'CLOSED') out.closedAt = now()
  if (pull.draft !== undefined) out.isDraft = pull.draft
  if (pull.labels) out.labels = { nodes: pull.labels.map((name) => ({ name, color: REPO_LABELS.find((label) => label.name === name)?.color ?? 'ededed' })) }
  const comments = { ...(out.comments ?? { nodes: [] }) }
  comments.nodes = [...(comments.nodes ?? []), ...pull.comments]
  comments.totalCount = comments.nodes.length
  out.comments = comments
  const reviews = { ...(out.reviews ?? { nodes: [] }) }
  reviews.nodes = [...(reviews.nodes ?? []), ...pull.reviews]
  reviews.totalCount = reviews.nodes.length
  out.reviews = reviews
  if (out.reviewThreads?.nodes) {
    out.reviewThreads = {
      ...out.reviewThreads,
      nodes: out.reviewThreads.nodes.map((thread: Json) => ({
        ...thread,
        isResolved: resolved.get(thread.id) ?? thread.isResolved,
        comments: { nodes: [...(thread.comments?.nodes ?? []), ...(replies.get(thread.id) ?? [])] },
      })),
    }
  }
  return out
}

function actionsOf(key: string, name: string, number: number, conversation: Json | null): Json {
  const pull = pullOf(key)
  const write = ['WRITE', 'ADMIN', 'MAINTAIN'].includes(permission)
  const state = pull.prState ?? conversation?.state ?? 'OPEN'
  const open = state === 'OPEN'
  const threads = (conversation?.reviewThreads?.nodes ?? []).map((thread: Json) => {
    const done = resolved.get(thread.id) ?? thread.isResolved
    return { id: thread.id, viewerCanResolve: write && !done, viewerCanUnresolve: write && done }
  })
  return {
    mergeCommitAllowed: true, squashMergeAllowed: true, rebaseMergeAllowed: false, autoMergeAllowed: true, deleteBranchOnMerge: false,
    viewerPermission: permission,
    labels: { nodes: REPO_LABELS },
    pullRequest: {
      id: `PR_${name}_${number}`, state, isDraft: pull.draft ?? conversation?.isDraft ?? false,
      title: pull.title ?? conversation?.title ?? '', body: pull.body ?? `The description of ${name}#${number}, as written.\n\n- one\n- two\n`,
      headRefOid: HEAD, viewerCanUpdate: write && state !== 'MERGED', viewerCanEnableAutoMerge: write && open && !pull.autoMerge,
      viewerCanDisableAutoMerge: write && open && !!pull.autoMerge, viewerCanMergeAsAdmin: admin && open,
      autoMergeRequest: pull.autoMerge ? { mergeMethod: pull.autoMerge } : null,
      reviewRequests: { nodes: pull.reviewers.map((login) => ({ requestedReviewer: { __typename: 'User', login } })) },
      reviewThreads: { nodes: threads },
    },
  }
}

const server = createServer(async (req, res) => {
  const chunks: Buffer[] = []
  for await (const chunk of req) chunks.push(chunk as Buffer)
  const raw = Buffer.concat(chunks).toString()
  const url = new URL(req.url ?? '/', 'http://x')
  if (process.env.MOCK_TRACE === '1' && !url.pathname.startsWith('/__mock')) console.log(`${new Date().toISOString().slice(11, 23)} request ${req.method} ${url.pathname} auth=${req.headers.authorization === 'bearer mock-token' ? 'ok' : JSON.stringify(req.headers.authorization)} type=${req.headers['content-type'] ?? '-'} length=${req.headers['content-length'] ?? '-'}`)
  try {
    if (url.pathname === '/__mock/writes') return send(res, 200, writes)
    const authorised = req.headers.authorization === `bearer ${TOKEN}`
    const body: Json = raw && req.headers['content-type']?.includes('json') ? JSON.parse(raw) : {}

    if (url.pathname === '/graphql' && req.method === 'POST' && authorised) {
      const { query, variables } = body as { query: string; variables: Json }
      if (query.includes('viewerCanUpdate')) {
        const key = `${variables.name}#${variables.number}`
        const conversationAnswer = await fetch(upstream + '/graphql', {
          method: 'POST', headers: { authorization: `bearer ${TOKEN}`, 'content-type': 'application/json' },
          body: JSON.stringify({ query: 'reviewThreads(first', variables }),
        }).then((answer) => answer.json() as Promise<Json>)
        const conversation = conversationAnswer.data?.repository?.pullRequest ?? null
        if (!conversation) return send(res, 200, { data: { repository: { pullRequest: null } } })
        return send(res, 200, { data: { repository: actionsOf(key, String(variables.name), Number(variables.number), conversation) } })
      }
      if (query.trimStart().startsWith('mutation')) {
        writes.push({ method: 'GRAPHQL', path: (/\{\s*(\w+)\(/.exec(query) ?? [])[1] ?? '', body: variables })
        const id = String(variables.id ?? '')
        const match = /^PR_(.+)_(\d+)$/.exec(id)
        const key = match ? `${match[1]}#${match[2]}` : ''
        const done = (name: string, payload: unknown = { id }) => send(res, 200, { data: { [name]: payload } })
        if (query.includes('markPullRequestReadyForReview')) { pullOf(key).draft = false; return done('markPullRequestReadyForReview', { pullRequest: { id } }) }
        if (query.includes('convertPullRequestToDraft')) { pullOf(key).draft = true; return done('convertPullRequestToDraft', { pullRequest: { id } }) }
        if (query.includes('enablePullRequestAutoMerge')) { pullOf(key).autoMerge = String(variables.method); return done('enablePullRequestAutoMerge', { pullRequest: { id } }) }
        if (query.includes('disablePullRequestAutoMerge')) { pullOf(key).autoMerge = null; return done('disablePullRequestAutoMerge', { pullRequest: { id } }) }
        if (query.includes('resolveReviewThread') || query.includes('unresolveReviewThread')) {
          if (fail === 'resolve') return send(res, 200, { data: { resolveReviewThread: null }, errors: [{ message: 'Resource not accessible by personal access token' }] })
          const unresolve = query.includes('unresolveReviewThread')
          resolved.set(id, !unresolve)
          return done(unresolve ? 'unresolveReviewThread' : 'resolveReviewThread', { thread: { id } })
        }
        if (query.includes('addPullRequestReviewThreadReply')) {
          const reply = { id: `RC_${++counter}`, bodyHTML: html(String(variables.body)), createdAt: now(), url: 'https://github.com/lumen-labs/harbor-api/pull/421#r1', diffHunk: '', authorAssociation: 'MEMBER', author: person }
          replies.set(id, [...(replies.get(id) ?? []), reply])
          return done('addPullRequestReviewThreadReply', { comment: { id: reply.id } })
        }
        return send(res, 200, { errors: [{ message: 'The stand-in server does not know this mutation' }] })
      }
      if (query.includes('reviewThreads(first')) {
        const answer = await pass(req, raw)
        const data = JSON.parse(answer.text) as Json
        const node = data.data?.repository?.pullRequest
        if (node) data.data.repository.pullRequest = overlay(`${variables.name}#${variables.number}`, node)
        return send(res, answer.status, data)
      }
    }

    const rest = /^\/repos\/([^/]+)\/([^/]+)\/(pulls|issues)\/(\d+)(\/.*)?$/.exec(url.pathname)
    if (rest && req.method !== 'GET' && authorised) {
      const [, , name, , numberText, tail = ''] = rest as string[]
      const number = Number(numberText)
      const key = `${name}#${number}`
      const pull = pullOf(key)
      writes.push({ method: req.method ?? '', path: url.pathname, body })
      if (process.env.MOCK_TRACE === '1') console.log(`recorded ${req.method} ${url.pathname} (${writes.length} writes)`)
      const refuse = (status: number, message: string, errors?: unknown[]) => send(res, status, { message, ...(errors ? { errors } : {}) })
      if (!['harbor-api#421', 'harbor-api#418', 'copper-ui#231'].includes(key)) return refuse(404, 'Not Found')
      if (permission === 'READ') return refuse(403, 'Resource not accessible by personal access token')
      if (tail === '/comments' && req.method === 'POST') {
        if (fail === 'comment') return refuse(422, 'Validation Failed', [{ resource: 'IssueComment', code: 'custom', message: 'Comment is too long' }])
        const comment = { id: `IC_${++counter}`, bodyHTML: html(String(body.body ?? '')), createdAt: now(), url: `https://github.com/lumen-labs/${name}/pull/${number}#issuecomment-1`, authorAssociation: 'MEMBER', author: person }
        pull.comments.push(comment)
        return send(res, 201, { id: counter, body: body.body })
      }
      if (tail === '' && req.method === 'PATCH') {
        if (fail === 'edit') return refuse(422, 'Validation Failed', [{ resource: 'PullRequest', code: 'custom', message: 'A pull request already exists for this branch' }])
        if (typeof body.title === 'string') pull.title = body.title
        if (typeof body.body === 'string') pull.body = body.body
        if (body.state === 'closed') pull.prState = 'CLOSED'
        if (body.state === 'open') {
          if (pull.prState === 'MERGED') return refuse(422, 'Validation Failed')
          pull.prState = 'OPEN'
        }
        return send(res, 200, { number })
      }
      if (tail === '/labels' && req.method === 'POST') {
        if (fail === 'labels') return refuse(403, 'Resource not accessible by personal access token')
        const have = pull.labels ?? ['bug', 'needs review']
        pull.labels = [...new Set([...have, ...(body.labels as string[])])]
        return send(res, 200, pull.labels.map((label) => ({ name: label })))
      }
      const label = /^\/labels\/(.+)$/.exec(tail)
      if (label && req.method === 'DELETE') {
        const gone = decodeURIComponent(label[1] as string)
        pull.labels = (pull.labels ?? ['bug', 'needs review']).filter((known) => known !== gone)
        return send(res, 200, pull.labels.map((known) => ({ name: known })))
      }
      if (tail === '/requested_reviewers') {
        const logins = (body.reviewers ?? []) as string[]
        if (req.method === 'POST') {
          if (logins.includes('stranger')) return refuse(422, 'Validation Failed', [{ message: 'Reviews may only be requested from collaborators. stranger is not a collaborator.' }])
          pull.reviewers = [...new Set([...pull.reviewers, ...logins])]
          return send(res, 201, { number })
        }
        pull.reviewers = pull.reviewers.filter((login) => !logins.includes(login))
        return send(res, 200, { number })
      }
      if (tail === '/reviews' && req.method === 'POST') {
        const verdict = ({ APPROVE: 'APPROVED', REQUEST_CHANGES: 'CHANGES_REQUESTED', COMMENT: 'COMMENTED' } as Json)[String(body.event)]
        if (!verdict) return refuse(422, 'Validation Failed')
        pull.reviews.push({ id: `PRR_${++counter}`, state: verdict, bodyHTML: body.body ? html(String(body.body)) : '', submittedAt: now(), url: `https://github.com/lumen-labs/${name}/pull/${number}#pullrequestreview-1`, author: person })
        return send(res, 200, { id: counter, state: verdict })
      }
      if (tail === '/merge' && req.method === 'PUT') {
        if (fail === 'merge') return refuse(405, 'Pull Request is not mergeable')
        if (key === 'harbor-api#421' && !admin) return refuse(405, 'Required status check "ci / test" is expected.')
        if (body.sha && (process.env.MOCK_LOCKED_HEAD === '1' || body.sha !== HEAD)) return refuse(409, 'Head branch was modified. Review and try the merge again.')
        if (pull.prState === 'CLOSED' || pull.prState === 'MERGED' || pull.draft) return refuse(405, 'Pull Request is not mergeable')
        pull.prState = 'MERGED'
        return send(res, 200, { sha: HEAD, merged: true, message: 'Pull Request successfully merged' })
      }
      return refuse(404, 'Not Found')
    }

    const answer = await pass(req, raw)
    res.writeHead(answer.status, Object.fromEntries([...answer.headers.entries()].filter(([name]) => !['content-encoding', 'content-length', 'transfer-encoding'].includes(name))))
    res.end(answer.text)
  } catch (error) {
    send(res, 500, { message: String(error) })
  }
})

server.listen(Number(process.argv[2] ?? 0), '127.0.0.1', () => {
  const address = server.address()
  if (address && typeof address === 'object') console.log(`listening http://127.0.0.1:${address.port} (token: ${TOKEN}, user: ${ME})`)
})

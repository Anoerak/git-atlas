// node mock-github-writes.mts [port]
// The stand-in server of apps/macos/tools with the writes to a pull request added: comments, title and description, labels, reviewers,
// reviews, merge, close, draft, auto-merge, the threads of a review, assignees, milestone, projects, reactions, editing and deleting a comment
// and the opening of a pull request (a head named "missing" is refused as having no commits). It starts that server on a port of its own and hands it every
// request it does not answer, so the lists, the inbox and the sign-in are the same. What it keeps is in memory. Every write is recorded
// at GET /__mock/writes (method, path, body; no token).
//   MOCK_PERMISSION=READ|TRIAGE|WRITE|ADMIN   what the viewer may do (default WRITE)
//   MOCK_ADMIN=1                              the viewer may merge past a blocked branch
//   MOCK_FAIL=comment|merge|edit|labels|resolve|create   makes that write answer with a refusal
//   MOCK_LOCKED_HEAD=1                        a merge that names the head is told the head moved
//   MOCK_PROJECTS=noscope                     the projects are refused the way a token without the project scope is refused
//   MOCK_TRACE=1                              prints each request (method, path, whether a token came) on stdout
//   MOCK_UPDATES=none|badsum|nosum|oversize   the releases of the updates: none newer, a wrong checksum, no checksum, a file longer than it says
//                                             (the default is a newer edge build and a newer stable one; the files are fetched from another
//                                             host name, and /__mock/downloads says which request carried a token)
import { spawn } from 'node:child_process'
import { createHash } from 'node:crypto'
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
const MILESTONES = [
  { number: 3, title: 'v0.2' },
  { number: 4, title: 'Linux beta' },
]
type ProjectRow = { id: string; number: number; title: string; closed?: boolean; canUpdate?: boolean }
const LINKED_PROJECTS: ProjectRow[] = [
  { id: 'PVT_roadmap', number: 1, title: 'Roadmap' },
  { id: 'PVT_locked', number: 5, title: 'Locked board' },
]
const OWNER_PROJECTS: ProjectRow[] = [
  { id: 'PVT_roadmap', number: 1, title: 'Roadmap' },
  { id: 'PVT_sprint', number: 2, title: 'Sprint board' },
  { id: 'PVT_backlog', number: 3, title: 'Backlog' },
  { id: 'PVT_old', number: 4, title: 'Old board', closed: true },
  { id: 'PVT_readonly', number: 6, title: 'Read only board', canUpdate: false },
]
// The cards of the pull requests in the projects, by "name#number". harbor-api#421 is in the sprint board at first.
const projectItems = new Map<string, { id: string; project: string; status: string | null }[]>([['harbor-api#421', [{ id: 'PVTI_sprint_421', project: 'PVT_sprint', status: 'In progress' }]]])
let itemCounter = 100
const PEOPLE = [
  { login: 'mira-k', name: 'Mira K' },
  { login: 'priya-n', name: 'Priya N' },
  { login: 'devon-t', name: 'Devon T' },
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
  assignees: string[]
  milestone?: number | null
  comments: Json[]
  autoMerge: string | null
  reviews: Json[]
}
// The threads of a review have ids of their own across all pull requests.
const resolved = new Map<string, boolean>()
// Comments are edited, deleted and reacted to by their node id, which is unique across pull requests.
const edited = new Map<string, string>()
const gone = new Set<string>()
const raw = new Map<string, string>()
const reactions = new Map<string, Map<string, { count: number; mine: boolean }>>()
let created = 0
const queries: string[] = []
const replies = new Map<string, Json[]>()
const pulls = new Map<string, Pull>()
const writes: { method: string; path: string; body: unknown }[] = []
const downloads: { path: string; token: boolean }[] = []
const PACKAGES: Record<string, string> = {
  '1': 'git-atlas-0.2.0-1.50-aarch64.pkg.tar.zst',
  '2': 'git-atlas-0.2.0-1.50-x86_64.pkg.tar.zst',
  '3': 'git-atlas-0.2.0-1.50.fc45.x86_64.rpm',
  '4': 'git-atlas-0.2.0-1.50.fc45.aarch64.rpm',
  '5': 'git-atlas-0.2.0-1.fc45.src.rpm',
}
const packageBytes = (id: string) => Buffer.from(`fake package ${id}\n`.repeat(300))
const checksum = (id: string) => createHash('sha256').update(packageBytes(id)).digest('hex')
const releasesBody = (origin: string) => {
  const mode = process.env.MOCK_UPDATES ?? ''
  const assets = Object.entries(PACKAGES).map(([id, name]) => ({
    name, url: `${origin}/repos/Anoerak/git-atlas/releases/assets/${id}`,
    size: mode === 'oversize' ? packageBytes(id).length - 5 : packageBytes(id).length,
    ...(mode === 'nosum' ? {} : { digest: `sha256:${mode === 'badsum' ? '0'.repeat(64) : checksum(id)}` }),
  }))
  if (mode === 'none') return []
  return [
    { tag_name: 'linux-edge', draft: false, prerelease: true, html_url: 'https://github.com/Anoerak/git-atlas/releases/tag/linux-edge', assets },
    { tag_name: 'macos-v9.9.9', draft: false, prerelease: false, html_url: 'https://github.com/Anoerak/git-atlas/releases/tag/macos-v9.9.9', assets: [] },
  ]
}
const pullOf = (key: string): Pull => {
  let pull = pulls.get(key)
  if (!pull) pulls.set(key, (pull = { reviewers: ['priya-n'], assignees: ['priya-n'], comments: [], autoMerge: null, reviews: [] }))
  return pull
}
const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const html = (text: string) => text.split(/\n{2,}/).map((part) => `<p>${escape(part).replace(/\n/g, '<br>')}</p>`).join('')
const ENTITIES: Record<string, string> = { lt: '<', gt: '>', amp: '&' }
// The inverse of html() for the text the stand-in rendered itself: tags are skipped by a scan, and the entities are decoded in one pass.
const strip = (text: string): string => {
  let out = ''
  let paragraphs = 0
  for (let i = 0; i < text.length; ) {
    if (text[i] !== '<') { out += text[i++]; continue }
    const end = text.indexOf('>', i)
    if (end < 0) { out += text[i++]; continue }
    const tag = text.slice(i + 1, end).trim().toLowerCase()
    if (tag === 'br' || tag === 'br/' || tag === 'br /') out += '\n'
    else if (tag === 'p' && paragraphs++ > 0) out += '\n\n'
    i = end + 1
  }
  return out.replace(/&(lt|gt|amp);/g, (_, name: string) => ENTITIES[name])
}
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
  out.assignees = { nodes: pull.assignees.map((login) => ({ login })) }
  if (pull.milestone !== undefined) out.milestone = pull.milestone === null ? null : { title: MILESTONES.find((known) => known.number === pull.milestone)?.title ?? 'milestone' }
  const fix = (comment: Json): Json => (edited.has(comment.id) ? { ...comment, bodyHTML: html(edited.get(comment.id) as string) } : comment)
  const live = (list: Json[]): Json[] => list.filter((comment) => !gone.has(comment.id)).map(fix)
  const comments = { ...(out.comments ?? { nodes: [] }) }
  comments.nodes = live([...(comments.nodes ?? []), ...pull.comments])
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
        comments: { nodes: live([...(thread.comments?.nodes ?? []), ...(replies.get(thread.id) ?? [])]) },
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
  const shown = conversation ? overlay(key, conversation) : null
  const groupsOf = (id: string) => [...(reactions.get(id) ?? new Map()).entries()].map(([content, one]) => ({ content, viewerHasReacted: one.mine, reactors: { totalCount: one.count } }))
  const accessOf = (comment: Json): Json => {
    const may = comment.author?.login === ME || write
    return { id: comment.id, body: edited.get(comment.id) ?? raw.get(comment.id) ?? strip(String(comment.bodyHTML ?? '')), viewerCanUpdate: may, viewerCanDelete: may, viewerCanReact: true, reactionGroups: groupsOf(comment.id) }
  }
  const threads = (shown?.reviewThreads?.nodes ?? []).map((thread: Json) => {
    const done = resolved.get(thread.id) ?? thread.isResolved
    return { id: thread.id, viewerCanResolve: write && !done, viewerCanUnresolve: write && done, comments: { nodes: (thread.comments?.nodes ?? []).map(accessOf) } }
  })
  return {
    mergeCommitAllowed: true, squashMergeAllowed: true, rebaseMergeAllowed: false, autoMergeAllowed: true, deleteBranchOnMerge: false,
    viewerPermission: permission,
    labels: { nodes: REPO_LABELS },
    assignableUsers: { nodes: PEOPLE },
    milestones: { nodes: MILESTONES },
    pullRequest: {
      id: `PR_${name}_${number}`, state, isDraft: pull.draft ?? conversation?.isDraft ?? false,
      title: pull.title ?? conversation?.title ?? '', body: pull.body ?? `The description of ${name}#${number}, as written.\n\n- one\n- two\n`,
      headRefOid: HEAD, viewerCanUpdate: write && state !== 'MERGED', viewerCanEnableAutoMerge: write && open && !pull.autoMerge,
      viewerCanDisableAutoMerge: write && open && !!pull.autoMerge, viewerCanMergeAsAdmin: admin && open,
      autoMergeRequest: pull.autoMerge ? { mergeMethod: pull.autoMerge } : null,
      reviewRequests: { nodes: pull.reviewers.map((login) => ({ requestedReviewer: { __typename: 'User', login } })) },
      viewerCanReact: true, reactionGroups: groupsOf(`PR_${name}_${number}`),
      milestone: shown?.milestone ?? null, assignees: shown?.assignees ?? { nodes: [] },
      comments: { nodes: (shown?.comments?.nodes ?? []).map(accessOf) },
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
    if (url.pathname === '/__mock/downloads') return send(res, 200, downloads)
    if (url.pathname === '/__mock/queries') return send(res, 200, queries)
    // The file itself, on another host name than the API: a request that carries the token there is what must never happen.
    const file = /^\/__download\/(\d+)$/.exec(url.pathname)
    if (file) {
      downloads.push({ path: url.pathname, token: Boolean(req.headers.authorization) })
      if (req.headers.authorization) return send(res, 400, { message: 'a token was sent to the file host' })
      res.writeHead(200, { 'content-type': 'application/octet-stream' })
      return void res.end(packageBytes(file[1]))
    }
    const origin = `http://${req.headers.host ?? '127.0.0.1'}`
    if (url.pathname === '/repos/Anoerak/git-atlas/releases' && req.headers.authorization === `bearer ${TOKEN}`) {
      const text = JSON.stringify(releasesBody(origin))
      const etag = `"${createHash('sha256').update(text).digest('hex').slice(0, 12)}"`
      if (req.headers['if-none-match'] === etag) { res.writeHead(304, { etag }); return void res.end() }
      res.writeHead(200, { 'content-type': 'application/json', etag })
      return void res.end(text)
    }
    // The inbox with threads of several reasons and places, answering by the query: no `all` is only the unread ones, and `participating`
    // is the threads of a person's own part (a stand-in's idea of it). The queries are kept at GET /__mock/queries.
    if (url.pathname === '/notifications' && process.env.MOCK_NOTES === 'mixed' && req.headers.authorization === `bearer ${TOKEN}`) {
      queries.push(url.search)
      const thread = (id: string, unread: boolean, reason: string, title: string, repo: string, type: string, number: number | null) => ({
        id, unread, reason, updated_at: `2026-12-29T${String(10 + Number(id.slice(-1))).padStart(2, '0')}:00:00Z`,
        subject: { title, url: number === null ? null : `https://api.github.com/repos/${repo}/${type === 'PullRequest' ? 'pulls' : 'issues'}/${number}`, type },
        repository: { full_name: repo, html_url: `https://github.com/${repo}` },
      })
      let all = [
        thread('9001', true, 'security_alert', 'A security vulnerability affects this repository', 'Anoerak/git-atlas', 'RepositoryVulnerabilityAlert', null),
        thread('9002', true, 'review_requested', 'Add the thing', 'Anoerak/git-atlas', 'PullRequest', 5),
        thread('9003', true, 'ci_activity', 'Checks failed on main', 'acme/harbor-api', 'CheckSuite', null),
        thread('9004', true, 'mention', 'Which port does it use?', 'acme/harbor-api', 'Issue', 12),
        thread('9005', false, 'subscribed', 'A thread you only watch', 'lumen/other', 'Issue', 3),
        thread('9006', true, 'comment', 'A new comment', 'lumen/other', 'Issue', 4),
      ]
      if (url.searchParams.get('all') !== 'true') all = all.filter((item) => item.unread)
      if (url.searchParams.get('participating') === 'true') all = all.filter((item) => ['review_requested', 'mention', 'comment', 'assign', 'team_mention'].includes(item.reason))
      res.writeHead(200, { 'content-type': 'application/json', 'x-poll-interval': '60' })
      return void res.end(JSON.stringify(all))
    }
    // A security alert thread of a type the app has no words for and with no subject address, next to an ordinary one.
    if (url.pathname === '/notifications' && process.env.MOCK_NOTES === 'alert' && req.headers.authorization === `bearer ${TOKEN}`) {
      const repository = { full_name: 'Anoerak/git-atlas', html_url: 'https://github.com/Anoerak/git-atlas' }
      res.writeHead(200, { 'content-type': 'application/json', 'x-poll-interval': '60' })
      return void res.end(JSON.stringify([
        { id: '9001', unread: true, reason: 'security_alert', updated_at: '2026-12-29T20:00:00Z', subject: { title: 'A security vulnerability in http-cache-semantics affects this repository', url: null, type: 'RepositoryVulnerabilityAlert' }, repository },
        { id: '9002', unread: true, reason: 'review_requested', updated_at: '2026-12-29T19:00:00Z', subject: { title: 'Add the thing', url: 'https://api.github.com/repos/Anoerak/git-atlas/pulls/5', type: 'PullRequest' }, repository },
      ]))
    }
    const asset = /^\/repos\/Anoerak\/git-atlas\/releases\/assets\/(\d+)$/.exec(url.pathname)
    if (asset && req.headers.authorization === `bearer ${TOKEN}` && PACKAGES[asset[1]]) {
      downloads.push({ path: url.pathname, token: true })
      const other = origin.replace('127.0.0.1', 'localhost')
      res.writeHead(302, { location: `${other}/__download/${asset[1]}` })
      return void res.end()
    }
    const authorised = req.headers.authorization === `bearer ${TOKEN}`
    const body: Json = raw && req.headers['content-type']?.includes('json') ? JSON.parse(raw) : {}

    if (url.pathname === '/graphql' && req.method === 'POST' && authorised) {
      const { query, variables } = body as { query: string; variables: Json }
      if (query.includes('projectsV2')) {
        if (process.env.MOCK_PROJECTS === 'noscope') {
          return send(res, 200, { data: { repository: { projectsV2: null, owner: null, pullRequest: { id: `PR_${variables.name}_${variables.number}`, projectItems: null } } }, errors: [{ type: 'INSUFFICIENT_SCOPES', path: ['repository', 'projectsV2'], message: "Your token has not been granted the required scopes to execute this query. The 'projectsV2' field requires one of the following scopes: ['read:project'], but your token has only been granted the: ['repo', 'read:org'] scopes." }] })
        }
        const all = [...LINKED_PROJECTS, ...OWNER_PROJECTS]
        const node = (project: ProjectRow) => ({ id: project.id, number: project.number, title: project.title, url: `https://github.com/orgs/lumen-labs/projects/${project.number}`, closed: project.closed ?? false, viewerCanUpdate: project.canUpdate ?? true })
        const items = (projectItems.get(`${variables.name}#${variables.number}`) ?? []).map((item) => ({ id: item.id, project: node(all.find((project) => project.id === item.project) as ProjectRow), fieldValueByName: item.status ? { name: item.status } : null }))
        return send(res, 200, { data: { repository: { projectsV2: { nodes: LINKED_PROJECTS.map(node) }, owner: { projectsV2: { nodes: OWNER_PROJECTS.map(node) } }, pullRequest: { id: `PR_${variables.name}_${variables.number}`, projectItems: { nodes: items } } } } })
      }
      if (query.includes('addProjectV2ItemById') || query.includes('deleteProjectV2Item')) {
        writes.push({ method: 'GRAPHQL', path: query.includes('addProjectV2ItemById') ? 'addProjectV2ItemById' : 'deleteProjectV2Item', body: variables })
        if (process.env.MOCK_PROJECTS === 'noscope' || variables.project === 'PVT_locked') {
          return send(res, 200, { data: { [query.includes('addProjectV2ItemById') ? 'addProjectV2ItemById' : 'deleteProjectV2Item']: null }, errors: [{ message: 'Resource not accessible by personal access token' }] })
        }
        const match = /^PR_(.+)_(\d+)$/.exec(String(variables.content ?? ''))
        if (query.includes('addProjectV2ItemById')) {
          const key = match ? `${match[1]}#${match[2]}` : ''
          const list = projectItems.get(key) ?? []
          const known = list.find((item) => item.project === variables.project)
          const id = known?.id ?? `PVTI_${++itemCounter}`
          if (!known) projectItems.set(key, [...list, { id, project: String(variables.project), status: null }])
          return send(res, 200, { data: { addProjectV2ItemById: { item: { id } } } })
        }
        for (const [key, list] of projectItems) projectItems.set(key, list.filter((item) => item.id !== variables.item))
        return send(res, 200, { data: { deleteProjectV2Item: { deletedItemId: String(variables.item) } } })
      }
      if (query.includes('defaultBranchRef')) {
        return send(res, 200, { data: { repository: { viewerPermission: permission, defaultBranchRef: { name: 'main' }, labels: { nodes: REPO_LABELS }, assignableUsers: { nodes: PEOPLE }, milestones: { nodes: MILESTONES } } } })
      }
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
        if (query.includes('updateIssueComment') || query.includes('updatePullRequestReviewComment')) {
          edited.set(id, String(variables.body))
          return done(query.includes('updateIssueComment') ? 'updateIssueComment' : 'updatePullRequestReviewComment', { id })
        }
        if (query.includes('deleteIssueComment') || query.includes('deletePullRequestReviewComment')) {
          gone.add(id)
          return done(query.includes('deleteIssueComment') ? 'deleteIssueComment' : 'deletePullRequestReviewComment', { clientMutationId: null })
        }
        if (query.includes('addReaction') || query.includes('removeReaction')) {
          const on = query.includes('addReaction')
          const mine = reactions.get(id) ?? new Map<string, { count: number; mine: boolean }>()
          const one = mine.get(String(variables.content)) ?? { count: 0, mine: false }
          if (on && !one.mine) Object.assign(one, { count: one.count + 1, mine: true })
          if (!on && one.mine) Object.assign(one, { count: one.count - 1, mine: false })
          if (one.count > 0) mine.set(String(variables.content), one)
          else mine.delete(String(variables.content))
          reactions.set(id, mine)
          return done(on ? 'addReaction' : 'removeReaction', { reaction: { content: variables.content } })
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

    const open = /^\/repos\/([^/]+)\/([^/]+)\/pulls$/.exec(url.pathname)
    if (open && req.method === 'POST' && authorised) {
      writes.push({ method: 'POST', path: url.pathname, body })
      if (fail === 'create') return send(res, 403, { message: 'Resource not accessible by personal access token' })
      if (body.head === 'missing') return send(res, 422, { message: 'Validation Failed', errors: [{ resource: 'PullRequest', code: 'custom', message: `No commits between ${body.base} and missing` }] })
      const number = 900 + ++created
      return send(res, 201, { number, html_url: `https://github.com/${open[1]}/${open[2]}/pull/${number}`, node_id: `PR_${open[2]}_${number}` })
    }

    // A bug report: the issue of the Git Atlas repository. MOCK_ISSUES=refuse answers what GitHub says to a token that may not write.
    if (url.pathname === '/repos/Anoerak/git-atlas/issues' && req.method === 'POST' && authorised) {
      writes.push({ method: 'POST', path: url.pathname, body })
      if (process.env.MOCK_ISSUES === 'refuse') return send(res, 403, { message: 'Resource not accessible by personal access token' })
      const number = 17 + created++
      return send(res, 201, { number, html_url: `https://github.com/Anoerak/git-atlas/issues/${number}` })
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
        raw.set(comment.id, String(body.body ?? ''))
        pull.comments.push(comment)
        return send(res, 201, { id: counter, body: body.body })
      }
      if (tail === '' && req.method === 'PATCH') {
        if (fail === 'edit') return refuse(422, 'Validation Failed', [{ resource: 'PullRequest', code: 'custom', message: 'A pull request already exists for this branch' }])
        if (typeof body.title === 'string') pull.title = body.title
        if (typeof body.body === 'string') pull.body = body.body
        if ('milestone' in body) pull.milestone = body.milestone === null ? null : Number(body.milestone)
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
      if (tail === '/assignees') {
        const logins = (body.assignees ?? []) as string[]
        if (req.method === 'POST') pull.assignees = [...new Set([...pull.assignees, ...logins])]
        else pull.assignees = pull.assignees.filter((login) => !logins.includes(login))
        return send(res, req.method === 'POST' ? 201 : 200, { number })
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
    console.error(error)
    send(res, 500, { message: 'The stand-in server failed on this request' })
  }
})

server.listen(Number(process.argv[2] ?? 0), '127.0.0.1', () => {
  const address = server.address()
  if (address && typeof address === 'object') console.log(`listening http://127.0.0.1:${address.port} (token: ${TOKEN}, user: ${ME})`)
})

// node mock-github.mts [port]
// A stand-in for the GitHub API that serves the invented board data (github-board.mts) on 127.0.0.1, so the app can be run and checked
// without a real token or network. It accepts one made-up token, "mock-token", keeps the inbox in memory so marking threads read,
// done or muted shows, and records which calls were made (no headers, no token) at GET /__mock/log.
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { board, conversations, details, notifications, patches, ME } from './github-board.mts'

const TOKEN = 'mock-token'
// MOCK_EXTRA=<n> adds n more review requests, so a list long enough to scroll can be tried. MOCK_FILES=<n> gives harbor-api#421 n changed
// files, served a hundred a page like GraphQL does, so a pull request with several pages of files can be tried.
// The files of one detail, a hundred at a time: the page after the cursor, which is the index to continue from.
const manyFiles = Number(process.env.MOCK_FILES ?? 0)
function withFiles(key: string, node: Record<string, unknown>, after: unknown): Record<string, unknown> {
  let all = ((node.files as { nodes?: unknown[] } | undefined)?.nodes ?? []) as unknown[]
  let changedFiles = node.changedFiles
  if (key === 'harbor-api#421' && manyFiles > 0) {
    all = Array.from({ length: manyFiles }, (_, i) => ({ path: `src/generated/group-${i % 12}/file-${i}.ts`, additions: 1 + (i % 7), deletions: i % 3, changeType: 'MODIFIED' }))
    changedFiles = manyFiles
  }
  const start = typeof after === 'string' ? Number(after) : 0
  const nodes = all.slice(start, start + 100)
  const end = start + nodes.length
  return { ...node, changedFiles, files: { nodes, pageInfo: { hasNextPage: end < all.length, endCursor: String(end) } } }
}

const extraReview = Array.from({ length: Number(process.env.MOCK_EXTRA ?? 0) }, (_, i) => {
  const node = structuredClone(board.review[0]) as Record<string, unknown>
  node.number = 900 + i
  node.title = `Extra review request ${i + 1}`
  node.url = String(node.url).replace(/\/\d+$/, `/${900 + i}`)
  return node
})
let inbox: Record<string, unknown>[] = structuredClone(notifications) as Record<string, unknown>[]
// Changes made while the app runs, so what the activity centre announces can be tried: GET /__mock/add-review, /__mock/fail-checks, /__mock/merge?n=409.
let liveMine = structuredClone(board.mine) as Record<string, unknown>[]
const addedReview: Record<string, unknown>[] = []
// Comments, reviews and merges made while the app runs land in this copy, so the panel shows them after it reads again.
type Page = { nodes: Record<string, unknown>[]; totalCount: number }
const milestones = [{ number: 3, title: 'v2.8' }, { number: 4, title: 'v3.0' }]
const reactions = new Map<string, boolean>()
const inProjects = new Map<string, Set<string>>()
// The text of a sample comment that only has its HTML. Repeated until nothing changes, so that no tag is left behind.
function textOf(html: string): string {
  let text = html
  let before: string
  do {
    before = text
    text = text.replace(/<[^>]+>/g, '')
  } while (text !== before)
  return text
}
// What the signed in person may do to each comment, and the reactions: two thumbs on the first one, plus theirs.
function access(talk: Talk, sample: boolean) {
  const groups = (id: string) => ['THUMBS_UP', 'THUMBS_DOWN', 'LAUGH', 'HOORAY', 'CONFUSED', 'HEART', 'ROCKET', 'EYES'].map((content) => {
    const mine = reactions.has(`${id} ${content}`)
    return { content, viewerHasReacted: mine, reactors: { totalCount: (mine ? 1 : 0) + (sample && content === 'THUMBS_UP' && id.startsWith('PR_') ? 2 : 0) } }
  })
  const one = (node: Record<string, unknown>, c = node as Comment) => ({ id: c.id, body: c.body ?? textOf(c.bodyHTML), viewerCanUpdate: c.author?.login === ME, viewerCanDelete: c.author?.login === ME, viewerCanReact: true, reactionGroups: groups(c.id) })
  return {
    viewerCanReact: true, reactionGroups: groups(`PR_${talk.number as number}`),
    comments: { nodes: talk.comments.nodes.map((n) => one(n)) },
    reviewThreads: { nodes: talk.reviewThreads.nodes.map((t) => ({ id: t.id, viewerCanReply: true, viewerCanResolve: !t.isResolved, viewerCanUnresolve: t.isResolved, comments: { nodes: t.comments.nodes.map((n) => one(n)) } })) },
  }
}
const repoLabels = [['bug', 'Something is broken'], ['enhancement', 'A new feature'], ['documentation', 'Docs only']].map(([name, description]) => ({ name, color: '0e8a16', description }))
type Comment = { id: string; body?: string; bodyHTML: string; author?: { login: string } }
type Talk = Record<string, unknown> & { assignees?: { nodes: { login: string }[] }; milestone?: { number: number; title: string } | null; labels?: { nodes: { name: string; color: string }[] }; asked?: string[]; title?: string; isDraft?: boolean; state?: string; comments: Page; reviews: Page; reviewThreads: { nodes: { id: string; isResolved: boolean; comments: Page }[] } }
let talks = structuredClone(conversations) as unknown as Record<string, Talk>
const HEAD = '0123456789abcdef0123456789abcdef01234567'
const safeHtml = (text: string): string => `<p>${text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')}</p>`
const added = (page: Page, entry: Record<string, unknown>): void => {
  page.nodes.push({ id: `MOCK_${page.nodes.length + 1}`, url: '', authorAssociation: 'MEMBER', author: { login: ME, avatarUrl: '' }, ...entry })
  page.totalCount += 1
}
const log: { method: string; path: string; note?: string }[] = []

const etagOf = (): string => `W/"${inbox.map((n) => `${n.id}:${n.unread}`).join(',')}"`
const send = (res: import('node:http').ServerResponse, status: number, body?: unknown, headers: Record<string, string> = {}): void => {
  const text = body === undefined ? '' : JSON.stringify(body)
  res.writeHead(status, { 'content-type': 'application/json', 'x-ratelimit-limit': '5000', ...headers })
  res.end(text)
}

// MOCK_DEVICE_DELAY=<seconds> is how long the device code takes to be approved (default 3).
let codeAt = 0
const server = createServer((req, res) => {
  const url = new URL(req.url ?? '/', 'http://127.0.0.1')
  let raw = ''
  req.on('data', (chunk) => (raw += chunk))
  req.on('end', () => {
    if (url.pathname === '/__mock/log') return send(res, 200, log)
    if (url.pathname === '/__mock/reset') {
      inbox = structuredClone(notifications) as Record<string, unknown>[]
      liveMine = structuredClone(board.mine) as Record<string, unknown>[]
      addedReview.length = 0
      talks = structuredClone(conversations) as unknown as Record<string, Talk>
      reactions.clear()
      inProjects.clear()
      log.length = 0
      return send(res, 200, { ok: true })
    }
    if (url.pathname === '/__mock/add-review') {
      const node = structuredClone(board.review[0]) as Record<string, unknown>
      node.number = 777 + addedReview.length
      node.title = 'Tighten the retry backoff'
      node.url = String(node.url).replace(/\/\d+$/, `/${node.number}`)
      addedReview.push(node)
      return send(res, 200, { ok: true })
    }
    if (url.pathname === '/__mock/fail-checks') {
      const node = liveMine.find((n) => n.number === 421) as { commits: { nodes: { commit: { statusCheckRollup: { state: string } } }[] } } | undefined
      if (node) node.commits.nodes[0]!.commit.statusCheckRollup.state = 'FAILURE'
      return send(res, 200, { ok: true })
    }
    if (url.pathname === '/__mock/merge') {
      const n = Number(url.searchParams.get('n'))
      const gone = liveMine.find((node) => node.number === n)
      liveMine = liveMine.filter((node) => node.number !== n)
      const found = Object.entries(details).find(([key]) => key.endsWith(`#${n}`))
      if (found) (found[1] as Record<string, unknown>).state = 'MERGED'
      else if (gone) {
        // The board has no detail for this one: make it from a merged one, so the lookup finds it merged.
        const made = structuredClone(details['harbor-api#418']) as Record<string, unknown>
        made.number = n
        made.title = gone.title
        made.url = gone.url
        details[`harbor-api#${n}`] = made
      }
      return send(res, 200, { ok: true })
    }
    if (url.pathname === '/__mock/avatar.png') {
      res.writeHead(200, { 'content-type': 'image/png' })
      return void res.end(readFileSync(new URL('./mock-avatar.png', import.meta.url)))
    }
    // A Gravatar stand-in: a picture for hashes ending in 0 to 7, none (404) for the rest, so the initials fallback shows too.
    if (url.pathname.startsWith('/__mock/gravatar/')) {
      const hash = url.pathname.slice('/__mock/gravatar/'.length)
      if (!/^[0-7]$/.test(hash.slice(-1))) return void res.writeHead(404).end()
      res.writeHead(200, { 'content-type': 'image/png' })
      return void res.end(readFileSync(new URL('./mock-avatar.png', import.meta.url)))
    }
    const entry: { method: string; path: string; note?: string } = { method: req.method ?? '', path: url.pathname + url.search }
    log.push(entry)
    // Device flow (no token needed): a code, "not yet" answers, then a token.
    // A release of the app itself, newer than any, to try the update check. Its file is a stand-in, not an app. Like GitHub for a
    // public repository, neither address asks for a token.
    if (url.pathname === '/repos/Anoerak/git-atlas/releases') {
      const file = Buffer.from('a stand-in for the Git Atlas download\n')
      const digest = `sha256:${createHash('sha256').update(file).digest('hex')}`
      const assets = [{ name: 'GitAtlas-9.9.9.zip', size: file.length, digest }]
      return send(res, 200, [{ tag_name: 'macos-v9.9.9', draft: false, prerelease: false, assets }])
    }
    if (url.pathname === '/Anoerak/git-atlas/releases/download/macos-v9.9.9/GitAtlas-9.9.9.zip') {
      res.writeHead(200, { 'content-type': 'application/zip' })
      return void res.end('a stand-in for the Git Atlas download\n')
    }

    if (url.pathname === '/login/device/code' && req.method === 'POST') {
      codeAt = Date.now()
      return send(res, 200, { device_code: 'mockdev', user_code: 'WDJB-MJHT', verification_uri: `http://127.0.0.1:${req.socket.localPort ?? 0}/login/device`, expires_in: 900, interval: 1 })
    }
    if (url.pathname === '/login/oauth/access_token' && req.method === 'POST') {
      const ready = Date.now() - codeAt > Number(process.env.MOCK_DEVICE_DELAY ?? 3) * 1000
      return send(res, 200, !ready ? { error: 'authorization_pending' } : { access_token: TOKEN, token_type: 'bearer', scope: 'repo' })
    }
    if (req.headers.authorization !== `bearer ${TOKEN}`) return send(res, 401, { message: 'Bad credentials' })

    if (url.pathname === '/user') return send(res, 200, { ...board.user, avatar_url: `http://127.0.0.1:${(req.socket.localPort ?? 0)}/__mock/avatar.png` }, { 'x-oauth-scopes': 'repo, read:org', 'github-authentication-token-expiration': '2027-03-01 00:00:00 UTC' })

    if (url.pathname === '/graphql' && req.method === 'POST') {
      const { query, variables } = JSON.parse(raw) as { query: string; variables: Record<string, unknown> }
      if (query.includes('search(type: ISSUE')) {
        const q = String(variables.q)
        entry.note = q.includes('author:@me') ? 'search mine' : 'search review'
        const nodes = q.includes('author:@me') ? liveMine : [...board.review, ...extraReview, ...addedReview]
        const picture = `http://127.0.0.1:${req.socket.localPort ?? 0}/__mock/avatar.png`
        const withPictures = nodes.map((n) => {
          const author = (n as { author?: { __typename?: string } }).author
          return author && author.__typename !== 'Bot' ? { ...n, author: { ...author, avatarUrl: picture } } : n
        })
        return send(res, 200, { data: { search: { pageInfo: { hasNextPage: false, endCursor: null }, nodes: withPictures } } })
      }
      // The actions query asks for the assignable people too.
      if (query.includes('assignableUsers') && !query.includes('viewerCanEnableAutoMerge')) {
        entry.note = `choices ${String(variables.name)}`
        const repository = {
          viewerPermission: 'WRITE', defaultBranchRef: { name: 'main' }, assignableUsers: { nodes: [{ login: ME }] },
          labels: { nodes: repoLabels },
          milestones: { nodes: [{ number: 3, title: 'v2.8' }] },
        }
        return send(res, 200, { data: { repository } })
      }
      if (query.includes('projectItems(')) {
        const key = `${String(variables.name)}#${String(variables.number)}`
        entry.note = `projects ${key}`
        const board = (id: string, title: string) => ({ id, title, closed: false, viewerCanUpdate: true })
        const in_ = inProjects.get(key) ?? new Set(['P_1'])
        const all = [board('P_1', 'Roadmap'), board('P_2', 'Triage')]
        return send(res, 200, { data: { repository: {
          projectsV2: { nodes: all }, owner: { projectsV2: { nodes: [] } },
          pullRequest: { id: `PR_${String(variables.number)}`, projectItems: { nodes: all.filter((p) => in_.has(p.id)).map((project) => ({ id: `I_${project.id}`, project, fieldValueByName: { name: 'In progress' } })) } },
        } } })
      }
      // Before the conversation: this query asks for the threads too.
      if (query.includes('viewerCanEnableAutoMerge')) {
        const key = `${String(variables.name)}#${String(variables.number)}`
        entry.note = `actions ${key}`
        const talk = talks[key]
        const pullRequest = talk
          ? {
              id: `PR_${String(variables.number)}`, state: talk.state, isDraft: talk.isDraft, title: talk.title, body: '', headRefOid: HEAD,
              viewerDidAuthor: liveMine.some((n) => n.number === variables.number), viewerCanEnableAutoMerge: true, viewerCanDisableAutoMerge: false, autoMergeRequest: null,
              viewerCanUpdate: true, labels: { nodes: talk.labels?.nodes ?? [] }, reviewRequests: { nodes: (talk.asked ?? []).map((login) => ({ requestedReviewer: { login } })) },
              reviewThreads: { nodes: talk.reviewThreads.nodes.map((t) => ({ id: t.id, viewerCanReply: true, viewerCanResolve: !t.isResolved, viewerCanUnresolve: t.isResolved })) },
            }
          : null
        if (pullRequest && talk) Object.assign(pullRequest, access(talk, variables.number === 421), { assignees: talk.assignees ?? { nodes: [] }, milestone: talk.milestone ?? null })
        return send(res, 200, { data: { repository: { assignableUsers: { nodes: [ME, 'priya-n', 'devon-t'].map((login) => ({ login })) }, milestones: { nodes: milestones }, labels: { nodes: repoLabels }, mergeCommitAllowed: true, squashMergeAllowed: true, rebaseMergeAllowed: false, autoMergeAllowed: true, viewerPermission: 'WRITE', pullRequest } } })
      }
      if (query.includes('reviewThreads(first')) {
        const key = `${String(variables.name)}#${String(variables.number)}`
        entry.note = `conversation ${key}`
        const picture = `http://127.0.0.1:${req.socket.localPort ?? 0}/__mock/avatar.png`
        const found = talks[key] ? JSON.parse(JSON.stringify(talks[key]).replaceAll('"avatarUrl":""', `"avatarUrl":"${picture}"`)) : null
        return send(res, 200, { data: { repository: { pullRequest: found } } })
      }
      if (query.includes('repository(owner:')) {
        const key = `${String(variables.name)}#${String(variables.number)}`
        entry.note = `detail ${key}${variables.after ? ` files after ${String(variables.after)}` : ''}`
        return send(res, 200, { data: { repository: { pullRequest: details[key] ? withFiles(key, details[key], variables.after) : null } } })
      }
      if (query.includes('ProjectV2')) {
        const add = query.includes('addProjectV2ItemById(')
        const key = 'harbor-api#421'
        const in_ = inProjects.get(key) ?? new Set(['P_1'])
        entry.note = `${add ? 'addProjectV2ItemById' : 'deleteProjectV2Item'} ${JSON.stringify(variables)}`
        if (add) in_.add(String(variables.project))
        else in_.delete(String(variables.project))
        inProjects.set(key, in_)
        return send(res, 200, { data: add ? { addProjectV2ItemById: { item: { id: 'I_new' } } } : { deleteProjectV2Item: { deletedItemId: String(variables.item) } } })
      }
      const mutation = /\b(addReaction|removeReaction|updateIssueComment|updatePullRequestReviewComment|deleteIssueComment|deletePullRequestReviewComment)\(/.exec(query)?.[1]
      if (mutation) {
        const id = String(variables.id)
        entry.note = `${mutation} ${id}${variables.content ? ` ${String(variables.content)}` : ''}${variables.body ? ` ${String(variables.body)}` : ''}`
        if (mutation === 'addReaction') reactions.set(`${id} ${String(variables.content)}`, true)
        if (mutation === 'removeReaction') reactions.delete(`${id} ${String(variables.content)}`)
        for (const talk of Object.values(talks)) {
          for (const list of [talk.comments, ...talk.reviewThreads.nodes.map((t) => t.comments)]) {
            const at = list.nodes.findIndex((c) => c.id === id)
            if (at < 0) continue
            if (mutation.startsWith('delete')) list.nodes.splice(at, 1)
            if (mutation.startsWith('update')) Object.assign(list.nodes[at]!, { body: String(variables.body), bodyHTML: safeHtml(String(variables.body)) })
          }
        }
        return send(res, 200, { data: { [mutation]: { clientMutationId: null } } })
      }
      return send(res, 200, { errors: [{ message: 'The stand-in server does not know this query' }] })
    }

    const edited = /^\/repos\/[^/]+\/([^/]+)\/(pulls|issues)\/(\d+)(?:\/(requested_reviewers|labels)(?:\/([^/]+))?)?$/.exec(url.pathname)
    if (edited) {
      const [, repo, kind, number, what, name] = edited
      const talk = talks[`${repo}#${number}`]
      const sent = (raw ? JSON.parse(raw) : {}) as { title?: string; state?: string; reviewers?: string[]; labels?: string[] }
      if (talk && kind === 'pulls' && !what && req.method === 'PATCH') {
        entry.note = `edit ${repo}#${number} ${raw}`
        if (sent.title) talk.title = sent.title
        if (sent.state) talk.state = sent.state.toUpperCase()
        return send(res, 200, {})
      }
      if (talk && what === 'requested_reviewers') {
        entry.note = `${req.method === 'DELETE' ? 'unask' : 'ask'} ${repo}#${number} ${raw}`
        const logins = sent.reviewers ?? []
        talk.asked = req.method === 'DELETE' ? (talk.asked ?? []).filter((l) => !logins.includes(l)) : [...(talk.asked ?? []), ...logins]
        return send(res, 201, {})
      }
      if (talk && what === 'labels') {
        entry.note = `${req.method === 'DELETE' ? 'unlabel' : 'label'} ${repo}#${number} ${name ?? raw}`
        const has = talk.labels?.nodes ?? []
        talk.labels = { nodes: req.method === 'DELETE' ? has.filter((l) => l.name !== decodeURIComponent(name ?? '')) : [...has, ...(sent.labels ?? []).map((n) => ({ name: n, color: '0e8a16' }))] }
        return send(res, 200, [])
      }
    }

    const opened = /^\/repos\/([^/]+)\/([^/]+)\/pulls$/.exec(url.pathname)
    if (opened && req.method === 'POST') {
      const [, owner, repo] = opened
      const sent = JSON.parse(raw) as { title?: string; head?: string; base?: string; draft?: boolean }
      entry.note = `open ${repo} ${sent.head} into ${sent.base}${sent.draft ? ' as a draft' : ''}`
      return send(res, 201, { number: 500, html_url: `https://github.com/${owner}/${repo}/pull/500` })
    }
    const people = /^\/repos\/[^/]+\/([^/]+)\/issues\/(\d+)(\/assignees)?$/.exec(url.pathname)
    const person = people && talks[`${people[1]}#${people[2]}`]
    if (people && person && (req.method === 'PATCH' || req.method === 'DELETE' || (req.method === 'POST' && people[3]))) {
      const sent = JSON.parse(raw) as { assignees?: string[]; milestone?: number | null }
      entry.note = `${req.method === 'DELETE' ? 'unassign' : people[3] ? 'assign' : 'milestone'} ${people[1]}#${people[2]} ${raw}`
      if (people[3]) {
        const has = person.assignees?.nodes.map((a) => a.login) ?? []
        const logins = sent.assignees ?? []
        person.assignees = { nodes: (req.method === 'DELETE' ? has.filter((l) => !logins.includes(l)) : [...has, ...logins]).map((login) => ({ login })) }
      } else person.milestone = milestones.find((m) => m.number === sent.milestone) ?? null
      return send(res, 200, {})
    }
    const extra = /^\/repos\/[^/]+\/([^/]+)\/issues\/(\d+)(\/(labels|assignees))?$/.exec(url.pathname)
    if (extra && (req.method === 'POST' || req.method === 'PATCH')) {
      entry.note = `${extra[4] ?? 'edit'} ${extra[1]}#${extra[2]} ${raw}`
      return send(res, 200, {})
    }

    const write = /^\/repos\/[^/]+\/([^/]+)\/(issues|pulls)\/(\d+)\/(comments|reviews|merge)$/.exec(url.pathname)
    if (write && (req.method === 'POST' || req.method === 'PUT')) {
      const [, repo, , number, what] = write
      const talk = talks[`${repo}#${number}`]
      entry.note = `${what} ${repo}#${number}`
      if (!talk) return send(res, 404, { message: 'Not Found' })
      const sent = JSON.parse(raw) as { body?: string; event?: string; sha?: string }
      const now = new Date().toISOString()
      if (what === 'comments') added(talk.comments, { bodyHTML: safeHtml(sent.body ?? ''), createdAt: now })
      if (what === 'reviews') added(talk.reviews, { state: sent.event === 'APPROVE' ? 'APPROVED' : sent.event === 'REQUEST_CHANGES' ? 'CHANGES_REQUESTED' : 'COMMENTED', bodyHTML: safeHtml(sent.body ?? ''), submittedAt: now })
      if (what === 'merge') {
        if (sent.sha !== HEAD) return send(res, 409, { message: 'Head branch was modified. Review and try the merge again.' })
        talk.state = 'MERGED'
        talk.mergedAt = now
        liveMine = liveMine.filter((n) => n.number !== Number(number))
        return send(res, 200, { merged: true })
      }
      return send(res, 201, { id: 1 })
    }

    if (url.pathname === '/notifications' && req.method === 'GET') {
      const headers = { 'x-poll-interval': '60', etag: etagOf() }
      if (req.headers['if-none-match'] === headers.etag) {
        entry.note = 'not modified'
        return send(res, 304, undefined, headers)
      }
      return send(res, 200, inbox, headers)
    }
    if (url.pathname === '/notifications' && req.method === 'PUT') {
      inbox.forEach((n) => (n.unread = false))
      return send(res, 205)
    }
    const files = /^\/repos\/[^/]+\/([^/]+)\/pulls\/(\d+)\/files$/.exec(url.pathname)
    if (files && req.method === 'GET') {
      const key = `${files[1]}#${files[2]}`
      entry.note = `files ${key}`
      return send(res, patches[key] ? 200 : 404, patches[key] ?? { message: 'Not Found' })
    }
    const thread = /^\/notifications\/threads\/([^/]+)(\/subscription)?$/.exec(url.pathname)
    if (thread) {
      const id = decodeURIComponent(thread[1] ?? '')
      if (thread[2] && req.method === 'PUT') return send(res, 200, { ignored: true })
      if (req.method === 'PATCH') {
        inbox.filter((n) => n.id === id).forEach((n) => (n.unread = false))
        return send(res, 205)
      }
      if (req.method === 'DELETE') {
        inbox = inbox.filter((n) => n.id !== id)
        return send(res, 204)
      }
    }
    send(res, 404, { message: 'Not Found' })
  })
})

server.listen(Number(process.argv[2] ?? 0), '127.0.0.1', () => {
  const address = server.address()
  if (address && typeof address === 'object') console.log(`listening http://127.0.0.1:${address.port} (token: ${TOKEN}, user: ${ME})`)
})

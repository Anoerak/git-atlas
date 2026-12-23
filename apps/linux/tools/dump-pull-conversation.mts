// node dump-pull-conversation.mts
// The extension's own mapping of a pull request conversation node, run on the invented board data of the macOS stand-in and on some odd nodes,
// as JSON on stdout: each case has the raw node and what the extension makes of it. The Rust tests run it and compare.
// The extension asks for `commitCount: commits { totalCount }` and the macOS app for `commits { totalCount }`; the stand-in answers the second,
// so the board nodes get the alias here. GIT_ATLAS_EXTENSION points at the extension folder (default: apps/vscode).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const { mapPullConversation } = await import(pathToFileURL(join(extension, 'src/core/pr/github/pull-detail-mapper.ts')).href)
const { conversations } = await import(pathToFileURL(resolve(import.meta.dirname, '../../macos/tools/github-board.mts')).href)

const who = (login: string) => ({ login, avatarUrl: `https://avatars.example/${login}` })
const note = (id: string | null, association: string | null, author: unknown = who('mira-k')) =>
  ({ id, bodyHTML: '<p>x</p>', createdAt: '2026-12-16T09:00:00Z', url: `https://github.com/a/odd/pull/1#${id}`, authorAssociation: association, author })

const odd: Record<string, Record<string, unknown>> = {
  'odd#1': {
    number: 1, title: 'Odd conversation', url: 'https://github.com/a/odd/pull/1', state: 'CLOSED', isDraft: true, createdAt: '2026-12-01T10:00:00Z',
    mergedAt: null, closedAt: '2026-12-02T10:00:00Z', headRefName: 'odd', baseRefName: 'main', mergeStateStatus: 'DIRTY', bodyHTML: '<p>Body</p>',
    author: null, mergedBy: null, commits: { totalCount: 1 },
    labels: { nodes: [{ name: 'a', color: '1d76db' }, { name: 'b', color: 'D93F0B' }, { name: 'c', color: 'fff' }, { name: 'd', color: '12345g' }, { name: 'e', color: 'red; x' }, { color: '00ff00' }, { name: 'f' }] },
    assignees: { nodes: [{ login: 'priya-n' }, {}, { login: 'devon-t' }] },
    comments: { totalCount: 9, nodes: [
      note('C1', 'OWNER'), note('C2', 'MEMBER'), note('C3', 'COLLABORATOR'), note('C4', 'CONTRIBUTOR'), note('C5', 'NONE'), note('C6', 'FIRST_TIMER'),
      note('C7', 'FIRST_TIME_CONTRIBUTOR'), note('C8', 'MANNEQUIN'), note('C9', 'SOMETHING_NEW'), note(null, 'OWNER'), note('C10', null, null),
    ] },
    reviews: { totalCount: 6, nodes: [
      { id: 'R1', state: 'APPROVED', bodyHTML: '', submittedAt: '2026-12-16T10:00:00Z', url: 'u', author: who('a') },
      { id: 'R2', state: 'CHANGES_REQUESTED', bodyHTML: '<p>no</p>', submittedAt: '2026-12-16T11:00:00Z', url: 'u', author: who('b') },
      { id: 'R3', state: 'DISMISSED', submittedAt: null, author: who('c') }, { id: 'R4', state: 'PENDING', author: who('d') },
      { id: 'R5', state: 'COMMENTED', author: null }, { id: 'R6', state: 'SOMETHING_NEW', author: who('e') }, { state: 'APPROVED' },
    ] },
    reviewThreads: { totalCount: 3, nodes: [
      { id: 'T1', isResolved: true, isOutdated: true, path: 'src/a.rs', line: null, comments: { nodes: [note('TC1', 'OWNER'), note(null, 'OWNER')] } },
      { id: 'T2', isResolved: false, isOutdated: false, path: 'src/b.rs', line: 14, comments: { nodes: [] } },
      { path: 'no-id.rs' },
    ] },
  },
  'odd#2': { number: 2, state: 'MERGED', mergedBy: { login: 'priya-n' }, mergedAt: '2026-12-10T10:00:00Z', author: who('mira-k'), commits: { totalCount: 4 } },
  'odd#3': { number: 3 },
  'odd#4': { title: 'no number' },
}

const cases = Object.entries({ ...conversations, ...odd }).map(([key, raw]) => {
  const repo = key.startsWith('odd#') ? 'a/odd' : `lumen-labs/${key.split('#')[0]}`
  const node = { ...raw, commitCount: (raw as { commits?: unknown }).commits }
  const mapped = mapPullConversation(node, repo) ?? null
  const comment = (c: { id: string; author: string; avatarUrl: string; association: string; createdAt: string; html: string; url: string; diffHunk: string }) =>
    ({ id: c.id, author: c.author, avatarUrl: c.avatarUrl, association: c.association, createdAt: c.createdAt, html: c.html, url: c.url, diffHunk: c.diffHunk })
  return {
    key, repo, node: raw,
    mapped: mapped && {
      number: mapped.number, title: mapped.title, url: mapped.url, state: mapped.state, isDraft: mapped.isDraft, author: mapped.author, avatarUrl: mapped.avatarUrl,
      createdAt: mapped.createdAt, mergedAt: mapped.mergedAt ?? null, closedAt: mapped.closedAt ?? null, mergedBy: mapped.mergedBy ?? null,
      branch: mapped.branch, base: mapped.base, commitCount: mapped.commitCount, descriptionHtml: mapped.descriptionHtml, labels: mapped.labels,
      assignees: mapped.assignees, mergeStatus: mapped.mergeStatus, commentCount: mapped.commentCount, reviewCount: mapped.reviewCount, threadCount: mapped.threadCount,
      comments: mapped.comments.map(comment),
      reviews: mapped.reviews.map((r: { id: string; author: string; avatarUrl: string; verdict: string; submittedAt: string; html: string; url: string }) =>
        ({ id: r.id, author: r.author, avatarUrl: r.avatarUrl, verdict: r.verdict, submittedAt: r.submittedAt, html: r.html, url: r.url })),
      threads: mapped.threads.map((t: { id: string; path: string; line?: number; isResolved: boolean; isOutdated: boolean; comments: never[] }) =>
        ({ id: t.id, path: t.path, line: t.line ?? null, isResolved: t.isResolved, isOutdated: t.isOutdated, comments: t.comments.map(comment) })),
    },
  }
})

process.stdout.write(JSON.stringify({ cases }))

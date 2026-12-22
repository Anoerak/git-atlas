import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { GraphFilter } from '../../src/core/model/graph.ts'
import { WIP_HASH } from '../../src/core/model/graph.ts'
import { avatarKey } from '../../src/host/git/avatar-key.ts'
import { readCommit } from '../../src/host/git/read-commit.ts'
import { readCompare } from '../../src/host/git/read-compare.ts'
import { readGraph } from '../../src/host/git/read-graph.ts'
import { readRefs } from '../../src/host/git/read-refs.ts'
import { readStatus } from '../../src/host/git/read-status.ts'
import { createFixture } from './harness.ts'
import { buildRichHistory } from './rich-history.ts'

const ALL: GraphFilter = { branches: 'all', remotes: true, tags: true, stashes: true }
const sorted = (items: string[]) => [...items].sort()

test('graph: the real history with the uncommitted row first, and nothing from notes or the stash', async () => {
  const { fx, hashes } = buildRichHistory()
  const graph = await readGraph(fx.repo.git, ALL, 50)
  assert.equal(graph.rows[0]!.hash, WIP_HASH)
  assert.deepEqual(graph.rows[0]!.wip, { staged: 1, changed: 1, untracked: 1 })
  assert.deepEqual(graph.rows.slice(1).map((row) => row.subject), ['Move readme', 'Merge branch feature', 'Add docs', 'Add feature', 'Initial commit'])
  assert.equal(graph.hasMore, false)
  assert.equal(graph.headHash, hashes.moved)
  assert.equal(graph.headName, 'main')
  const merge = graph.rows.find((row) => row.hash === hashes.merge)!
  assert.equal(merge.parents.length, 2)
  assert.equal(merge.lane.merge, true)
  assert.ok(graph.laneCount >= 2)
})

test('graph: badges land on the right commits', async () => {
  const { fx, hashes } = buildRichHistory()
  const graph = await readGraph(fx.repo.git, ALL, 50)
  const labels = (hash: string) => graph.rows.find((row) => row.hash === hashes[hash as keyof typeof hashes])!.badges.map((badge) => `${badge.kind}:${badge.label}`)
  assert.deepEqual(sorted(labels('moved')), ['head:main', 'stash:stash@{0}'])
  assert.deepEqual(sorted(labels('merge')), ['remote:origin/main'])
  assert.deepEqual(sorted(labels('feature')), ['local:feature', 'remote:origin/feature'].sort())
  assert.deepEqual(labels('docs'), ['tag:v1'])
})

test('graph: paging reports more history and drops the extra commit', async () => {
  const { fx } = buildRichHistory()
  const graph = await readGraph(fx.repo.git, ALL, 3)
  assert.equal(graph.rows.length, 4)
  assert.equal(graph.hasMore, true)
})

test('graph: filters narrow what is listed', async () => {
  const { fx } = buildRichHistory()
  const main = await readGraph(fx.repo.git, { ...ALL, branches: ['main'] }, 50)
  assert.equal(main.rows.length, 6)
  const feature = await readGraph(fx.repo.git, { ...ALL, branches: ['feature'] }, 50)
  assert.deepEqual(feature.rows.slice(1).map((row) => row.subject), ['Add feature', 'Initial commit'])
  const noTags = await readGraph(fx.repo.git, { branches: 'all', remotes: true, tags: false, stashes: false }, 50)
  assert.ok(noTags.rows.every((row) => row.badges.every((badge) => badge.kind !== 'tag' && badge.kind !== 'stash')))
})

test('graph: a repository without commits shows only its uncommitted row', async () => {
  const fx = createFixture(false)
  fx.write('first.txt', 'x\n')
  const graph = await readGraph(fx.repo.git, ALL, 50)
  assert.deepEqual(graph.rows.map((row) => row.hash), [WIP_HASH])
  assert.equal(graph.headHash, null)
  assert.equal((await readStatus(fx.repo.git)).branch, 'main')
  assert.deepEqual((await readRefs(fx.repo.git)).head, { name: 'main', hash: null })
})

test('refs: branches, remotes, tags, stashes, tracking and merged state', async () => {
  const { fx, hashes } = buildRichHistory()
  const refs = await readRefs(fx.repo.git)
  assert.deepEqual(refs.branches.map((ref) => ref.name).sort(), ['feature', 'main'])
  assert.deepEqual(refs.remotes.map((ref) => ref.name).sort(), ['origin/feature', 'origin/main'])
  assert.deepEqual(refs.tags.map((ref) => [ref.name, ref.hash]), [['v1', hashes.docs]])
  assert.deepEqual(refs.remoteNames, ['origin'])
  assert.equal(refs.stashes.length, 1)
  assert.match(refs.stashes[0]!.message, /wip stash/)
  assert.equal(refs.stashes[0]!.base, hashes.moved)
  const main = refs.branches.find((ref) => ref.name === 'main')!
  assert.deepEqual([main.current, main.upstream, main.ahead, main.behind], [true, 'origin/main', 1, 0])
  assert.equal(refs.branches.find((ref) => ref.name === 'feature')!.merged, true)
  assert.deepEqual(refs.head, { name: 'main', hash: hashes.moved })
})

test('status: staged, changed and untracked files with line counts and unusual names', async () => {
  const { fx } = buildRichHistory()
  const status = await readStatus(fx.repo.git)
  assert.deepEqual([status.branch, status.upstream, status.ahead, status.behind, status.operation], ['main', 'origin/main', 1, 0, null])
  assert.deepEqual(status.staged.map((file) => [file.path, file.status, file.additions]), [['staged.txt', 'A', 1]])
  assert.deepEqual(status.changed.map((file) => [file.path, file.status, file.additions, file.deletions]), [['docs/guide.md', 'M', 1, 0]])
  assert.deepEqual(status.untracked.map((file) => file.path), ['ünï code.txt'])
})

test('commit detail: root, rename and merge commits list the right files', async () => {
  const { fx, hashes } = buildRichHistory()
  const root = await readCommit(fx.repo.git, hashes.root)
  assert.deepEqual(root.detail.parents, [])
  assert.deepEqual(root.files.map((file) => [file.path, file.status]), [['README.md', 'A']])
  const moved = await readCommit(fx.repo.git, hashes.moved)
  assert.deepEqual(moved.files.map((file) => [file.status, file.path, file.oldPath]), [['R', 'docs/README.md', 'README.md']])
  assert.equal(moved.detail.subject, 'Move readme')
  const merge = await readCommit(fx.repo.git, hashes.merge)
  assert.deepEqual(merge.files.map((file) => file.path), ['feature.txt'])
  assert.equal(merge.detail.authorName, 'Ada Tester')
})

test('compare: commits, merge base and files agree with git in every mode', async () => {
  const { fx, hashes } = buildRichHistory()
  const names = (...args: string[]) => fx.git('diff', '--name-only', ...args, '--').split('\n').filter(Boolean).sort()
  const tips = await readCompare(fx.repo.git, 'feature', 'main', 'tips')
  assert.equal(tips.targetCount, 3)
  assert.equal(tips.baseCount, 0)
  assert.equal(tips.mergeBase, hashes.feature)
  assert.deepEqual(tips.onlyInTarget.map((commit) => commit.subject), ['Move readme', 'Merge branch feature', 'Add docs'])
  assert.deepEqual(tips.files.map((file) => file.path).sort(), names('feature', 'main'))
  const sinceBase = await readCompare(fx.repo.git, 'feature', 'main', 'merge-base')
  assert.deepEqual(sinceBase.files.map((file) => file.path).sort(), names('feature...main'))
  const tree = await readCompare(fx.repo.git, 'feature', 'HEAD', 'working-tree')
  assert.deepEqual(tree.files.map((file) => file.path).sort(), names('feature'))
  assert.equal(tree.additions, tree.files.reduce((sum, file) => sum + (file.additions ?? 0), 0))
})

test('status: the last fetch time comes from the clone, not from this session', async () => {
  const fx = createFixture()
  assert.equal((await readStatus(fx.repo.git)).fetchedAt, null)
  fx.git('fetch', '-q')
  const fetchedAt = (await readStatus(fx.repo.git)).fetchedAt
  assert.ok(fetchedAt !== null && Math.abs(Date.now() - fetchedAt) < 10_000)
})

test('avatars: graph rows and commit details carry the hash of the author email, never the address', async () => {
  const { fx, hashes } = buildRichHistory()
  const expected = avatarKey('ada@example.com')
  const graph = await readGraph(fx.repo.git, ALL, 50)
  assert.equal(graph.rows[0]!.avatar, '')
  for (const row of graph.rows.slice(1)) assert.equal(row.avatar, expected)
  assert.equal((await readCommit(fx.repo.git, hashes.merge)).authorAvatar, expected)
  assert.ok(!JSON.stringify(graph).includes('ada@example.com'))
})

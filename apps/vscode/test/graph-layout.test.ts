import assert from 'node:assert/strict'
import { test } from 'node:test'
import { badgesFor, indexBadges } from '../src/core/graph/badges.ts'
import { graphWidth, laneX, rowPaths } from '../src/core/graph/geometry.ts'
import { layoutGraph, WIP_COLOR } from '../src/core/graph/layout.ts'
import type { LayoutEntry } from '../src/core/graph/layout.ts'
import { buildGraphRows } from '../src/core/graph/rows.ts'
import type { CommitRecord } from '../src/core/model/commit.ts'
import type { RefRecord, RefsData } from '../src/core/model/ref.ts'

const entry = (hash: string, parents: string[], wip = false): LayoutEntry => ({ hash, parents, wip })

test('a straight history stays in one lane', () => {
  const layout = layoutGraph([entry('c', ['b']), entry('b', ['a']), entry('a', [])])
  assert.deepEqual(layout.rows.map((row) => row.column), [0, 0, 0])
  assert.equal(layout.laneCount, 1)
  assert.deepEqual(layout.rows[0]!.segments.map((s) => s.kind), ['out'])
  assert.deepEqual(layout.rows[1]!.segments.map((s) => s.kind), ['in', 'out'])
  assert.deepEqual(layout.rows[2]!.segments.map((s) => s.kind), ['in'])
})

test('a merge opens a second lane that converges on the common ancestor', () => {
  const layout = layoutGraph([entry('m', ['a', 'b']), entry('a', ['base']), entry('b', ['base']), entry('base', [])])
  assert.deepEqual(layout.rows.map((row) => row.column), [0, 0, 1, 0])
  assert.equal(layout.rows[0]!.merge, true)
  assert.equal(layout.laneCount, 2)
  const converging = layout.rows[3]!.segments.filter((s) => s.kind === 'in')
  assert.deepEqual(converging.map((s) => [s.from, s.to]), [[0, 0], [1, 0]])
  assert.notEqual(layout.rows[0]!.color, layout.rows[2]!.color)
})

test('a free lane is reused once every branch has ended', () => {
  const layout = layoutGraph([entry('m', ['a', 'b']), entry('b', ['base']), entry('a', ['base']), entry('base', []), entry('x', ['y']), entry('y', [])])
  assert.equal(layout.rows[4]!.column, 0)
  assert.equal(layout.laneCount, 2)
})

test('the uncommitted row is dashed and hands a real colour to the commit below', () => {
  const layout = layoutGraph([entry('wip', ['head'], true), entry('head', ['root']), entry('root', [])])
  const out = layout.rows[0]!.segments.find((s) => s.kind === 'out')!
  assert.equal(out.dashed, true)
  assert.equal(out.color, WIP_COLOR)
  assert.equal(layout.rows[0]!.color, WIP_COLOR)
  assert.ok(layout.rows[1]!.color >= 0)
  assert.equal(layout.rows[1]!.column, 0)
})

test('lane colours cycle through the palette', () => {
  const entries = Array.from({ length: 8 }, (_, i) => entry(`t${i}`, [`root`]))
  const layout = layoutGraph([...entries, entry('root', [])], 6)
  assert.ok(layout.rows.every((row) => row.color < 6))
  assert.equal(layout.rows[6]!.color, 0)
})

test('row geometry joins segments of one colour and keeps dashed ones apart', () => {
  const geometry = { rowHeight: 44, laneWidth: 14, padding: 8 }
  const layout = layoutGraph([entry('m', ['a', 'b']), entry('a', ['base']), entry('b', ['base']), entry('base', [])])
  const paths = rowPaths(geometry, layout.rows[1]!)
  assert.equal(paths.length, new Set(paths.map((p) => `${p.color}:${p.dashed}`)).size)
  assert.equal(laneX(geometry, 0), 15)
  assert.equal(graphWidth(geometry, 2), 16 + 28)
  assert.ok(rowPaths(geometry, layout.rows[0]!).some((p) => p.d.includes('C')))
})

function ref(overrides: Partial<RefRecord>): RefRecord {
  return { fullName: '', name: '', kind: 'branch', hash: 'h1', current: false, upstream: null, ahead: 0, behind: 0, merged: false, remote: null, ...overrides }
}

const refs: RefsData = {
  branches: [ref({ name: 'main', current: true, upstream: 'origin/main', hash: 'h1' }), ref({ name: 'topic', hash: 'h2' })],
  remotes: [ref({ name: 'origin/main', kind: 'remote', remote: 'origin', hash: 'h1' }), ref({ name: 'origin/only', kind: 'remote', remote: 'origin', hash: 'h2' })],
  remoteNames: ['origin'],
  tags: [ref({ name: 'v1', kind: 'tag', hash: 'h1' })],
  stashes: [{ ref: 'stash@{0}', hash: 's', base: 'h2', message: 'WIP', time: 1 }],
  head: { name: 'main', hash: 'h1' },
}

test('a local branch and its upstream on one commit become a single badge', () => {
  const badges = badgesFor('h1', indexBadges(refs, true, true))
  assert.deepEqual(badges.map((b) => [b.label, b.kind, b.both]), [['main', 'head', true], ['v1', 'tag', false]])
})

test('remote-only branches and stashes keep their own badges and tags can be hidden', () => {
  const badges = badgesFor('h2', indexBadges(refs, false, true))
  assert.deepEqual(badges.map((b) => b.kind), ['local', 'remote', 'stash'])
  assert.equal(badgesFor('h1', indexBadges(refs, false, false)).some((b) => b.kind === 'tag'), false)
})

test('a detached HEAD gets a HEAD badge on its commit', () => {
  const detached: RefsData = { ...refs, branches: [], head: { name: null, hash: 'h2' } }
  assert.equal(badgesFor('h2', indexBadges(detached, true, true))[0]!.label, 'HEAD')
})

const noKey = () => ''
const commit = (hash: string, parents: string[], subject: string, author = 'Ada'): CommitRecord => ({ hash, parents, authorName: author, authorEmail: '', authorTime: 100, subject })

test('graph rows put the uncommitted row first and carry badges', () => {
  const data = buildGraphRows({ avatarKey: noKey, commits: [commit('h1', ['h2'], 'Top'), commit('h2', [], 'Root')], refs, wip: { staged: 1, changed: 0, untracked: 2 }, hasMore: false, showTags: true, showStashes: true })
  assert.equal(data.rows.length, 3)
  assert.equal(data.rows[0]!.wip?.untracked, 2)
  assert.equal(data.rows[1]!.badges[0]!.label, 'main')
  assert.equal(data.headHash, 'h1')
})

test('no uncommitted row without changes', () => {
  const data = buildGraphRows({ avatarKey: noKey, commits: [commit('h1', [], 'Only')], refs, wip: null, hasMore: true, showTags: true, showStashes: true })
  assert.equal(data.rows.length, 1)
  assert.equal(data.hasMore, true)
})

test('a lane stays open for a parent that is not in the loaded page', () => {
  const layout = layoutGraph([entry('a', ['cut-off']), entry('b', [])])
  assert.equal(layout.rows[1]!.column, 1)
  assert.deepEqual(layout.rows[1]!.segments.map((s) => s.kind), ['through'])
})

test('a repository without commits still gets its uncommitted row', () => {
  const unborn: RefsData = { branches: [], remotes: [], remoteNames: [], tags: [], stashes: [], head: { name: 'main', hash: null } }
  const data = buildGraphRows({ avatarKey: noKey, commits: [], refs: unborn, wip: { staged: 0, changed: 0, untracked: 1 }, hasMore: false, showTags: true, showStashes: true })
  assert.equal(data.rows.length, 1)
  assert.deepEqual(data.rows[0]!.parents, [])
  assert.equal(data.rows[0]!.lane.column, 0)
  assert.equal(buildGraphRows({ avatarKey: noKey, commits: [], refs: unborn, wip: null, hasMore: false, showTags: true, showStashes: true }).rows.length, 0)
})

test('graph rows carry the avatar key of the author, and none for the uncommitted row', () => {
  const withEmail = { ...commit('h1', [], 'Only'), authorEmail: 'Ada@Example.com' }
  const data = buildGraphRows({ avatarKey: (email) => `key:${email}`, commits: [withEmail], refs, wip: { staged: 1, changed: 0, untracked: 0 }, hasMore: false, showTags: true, showStashes: true })
  assert.equal(data.rows[0]!.avatar, '')
  assert.equal(data.rows[1]!.avatar, 'key:Ada@Example.com')
})

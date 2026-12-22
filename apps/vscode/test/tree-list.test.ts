import assert from 'node:assert/strict'
import { test } from 'node:test'
import { bucketOf } from '../src/core/graph/buckets.ts'
import { focusKeys, focusSet } from '../src/core/graph/focus.ts'
import { rowPaths } from '../src/core/graph/geometry.ts'
import { layoutGraph } from '../src/core/graph/layout.ts'
import { buildListRows } from '../src/core/graph/list-rows.ts'
import type { ListContext, ViewOptions } from '../src/core/graph/list-rows.ts'
import { relate } from '../src/core/graph/relation.ts'
import { buildGraphRows } from '../src/core/graph/rows.ts'
import { buildLogArgs } from '../src/core/git/log-args.ts'
import { parseContaining, branchOfRev } from '../src/core/git/parse-contains.ts'
import { parseTrack } from '../src/core/git/parse-track.ts'
import type { CommitRecord } from '../src/core/model/commit.ts'
import type { GraphRow } from '../src/core/model/graph.ts'
import { WIP_HASH } from '../src/core/model/graph.ts'
import type { RefsData } from '../src/core/model/ref.ts'
import { DEFAULT_PREFS } from '../src/core/model/repo.ts'
import { bucketActivity } from '../src/core/tree/activity.ts'

const DAY = 86_400
const NOW_MS = new Date(2026, 11, 16, 12, 0, 0).getTime()
const NOW = NOW_MS / 1000

const noRefs: RefsData = { branches: [], remotes: [], remoteNames: [], tags: [], stashes: [], head: { name: 'main', hash: null } }
const commit = (hash: string, parents: string[], authorTime = NOW, author = 'Ada'): CommitRecord => ({ hash, parents, authorName: author, authorEmail: '', authorTime, subject: `Subject ${hash}` })

function rowsOf(commits: CommitRecord[], refs: RefsData = noRefs, firstParent = false): GraphRow[] {
  return buildGraphRows({ avatarKey: () => '', commits, refs, wip: null, hasMore: false, showTags: true, showStashes: true, firstParent }).rows
}

const options = (change: Partial<ViewOptions> = {}): ViewOptions => ({ collapseRuns: true, runLength: 3, separators: false, ...change })
const context = (change: Partial<ListContext> = {}): ListContext => ({ now: NOW_MS, selected: null, headHash: null, pinned: new Set(), expanded: new Set(), ...change })
const shape = (rows: ReturnType<typeof buildListRows>): string[] => rows.map((row) => (row.type === 'commit' ? row.row.hash : row.type === 'run' ? `run:${row.rows.length}` : `sep:${row.label}`))

// c6 is the tip and c1 the root; c5 to c2 are plain.
const line = (): GraphRow[] => rowsOf([commit('c6', ['c5']), commit('c5', ['c4']), commit('c4', ['c3']), commit('c3', ['c2']), commit('c2', ['c1']), commit('c1', [])])

test('runs of plain commits fold into one line, and the tip and the root stay', () => {
  assert.deepEqual(shape(buildListRows(line(), options(), context())), ['c6', 'run:4', 'c1'])
})

test('folding is off unless asked for, and short runs stay as they are', () => {
  assert.deepEqual(shape(buildListRows(line(), options({ collapseRuns: false }), context())), ['c6', 'c5', 'c4', 'c3', 'c2', 'c1'])
  assert.deepEqual(shape(buildListRows(line(), options({ runLength: 5 }), context())), ['c6', 'c5', 'c4', 'c3', 'c2', 'c1'])
})

test('an opened run, the selected commit, HEAD and a pinned commit all stay out of a fold', () => {
  assert.deepEqual(shape(buildListRows(line(), options(), context({ expanded: new Set(['c5']) }))), ['c6', 'c5', 'c4', 'c3', 'c2', 'c1'])
  assert.deepEqual(shape(buildListRows(line(), options({ runLength: 2 }), context({ selected: 'c3' }))), ['c6', 'run:2', 'c3', 'c2', 'c1'])
  assert.deepEqual(shape(buildListRows(line(), options({ runLength: 2 }), context({ headHash: 'c4' }))), ['c6', 'c5', 'c4', 'run:2', 'c1'])
  assert.deepEqual(shape(buildListRows(line(), options({ runLength: 2 }), context({ pinned: new Set(['c3']) }))), ['c6', 'run:2', 'c3', 'c2', 'c1'])
})

test('a commit with a branch or tag on it is never folded', () => {
  const refs: RefsData = { ...noRefs, tags: [{ fullName: '', name: 'v1', kind: 'tag', hash: 'c4', current: false, upstream: null, ahead: 0, behind: 0, merged: false, remote: null }] }
  const rows = rowsOf([commit('c6', ['c5']), commit('c5', ['c4']), commit('c4', ['c3']), commit('c3', ['c2']), commit('c2', ['c1']), commit('c1', [])], refs)
  assert.deepEqual(shape(buildListRows(rows, options({ runLength: 2 }), context())), ['c6', 'c5', 'c4', 'run:2', 'c1'])
})

test('a merge and the commits beside it are not folded', () => {
  const rows = rowsOf([commit('m', ['a', 'b']), commit('a', ['base']), commit('b', ['base']), commit('base', [])])
  assert.deepEqual(shape(buildListRows(rows, options({ runLength: 2 }), context())), ['m', 'a', 'b', 'base'])
})

test('date headings count the commits under them and carry the lanes that run past', () => {
  const rows = rowsOf([commit('t2', ['t1'], NOW), commit('t1', ['y1'], NOW - 30 * 60), commit('y1', ['w1'], NOW - DAY), commit('w1', [], NOW - 3 * DAY)])
  const list = buildListRows(rows, options({ collapseRuns: false, separators: true }), context())
  assert.deepEqual(shape(list), ['sep:Today', 't2', 't1', 'sep:Yesterday', 'y1', 'sep:Last 7 days', 'w1'])
  const heading = list[3]!
  assert.equal(heading.type === 'sep' && heading.count, 1)
  assert.ok(heading.type === 'sep' && heading.segments.length > 0 && heading.segments.every((segment) => segment.kind === 'through'))
})

test('a run does not span two headings', () => {
  const rows = rowsOf([commit('a6', ['a5'], NOW), commit('a5', ['a4'], NOW), commit('a4', ['a3'], NOW), commit('a3', ['a2'], NOW - 10 * DAY), commit('a2', ['a1'], NOW - 10 * DAY), commit('a1', [], NOW - 10 * DAY)])
  const list = buildListRows(rows, options({ runLength: 2, separators: true }), context())
  assert.deepEqual(shape(list).filter((item) => item.startsWith('sep')).length, 2)
})

test('headings follow today, yesterday, last week and then months', () => {
  assert.equal(bucketOf(NOW, NOW_MS).label, 'Today')
  assert.equal(bucketOf(NOW - DAY, NOW_MS).label, 'Yesterday')
  assert.equal(bucketOf(NOW - 4 * DAY, NOW_MS).label, 'Last 7 days')
  const older = bucketOf(NOW - 40 * DAY, NOW_MS)
  assert.ok(older.rank > 3 && !older.label.includes('Today'))
  assert.ok(bucketOf(NOW - 400 * DAY, NOW_MS).label.includes(String(new Date(NOW_MS - 400 * DAY * 1000).getFullYear())))
})

// main: m1 <- m2 (tip); feature leaves m1: f1 <- f2 (tip).
const fork = (): GraphRow[] => rowsOf([commit('f2', ['f1']), commit('m2', ['m1']), commit('f1', ['m1']), commit('m1', [])])

test('a branch lights up what it has and the main branch does not', () => {
  assert.deepEqual([...focusSet(fork(), 'f2', 'm2', false)].sort(), ['f1', 'f2'])
})

test('the main branch and a branch without commits of its own light up along first parents', () => {
  assert.deepEqual([...focusSet(fork(), 'm2', 'm2', false)].sort(), ['m1', 'm2'])
  assert.deepEqual([...focusSet(fork(), 'm1', 'm2', false)], ['m1'])
})

test('the uncommitted row belongs to the checked-out branch', () => {
  const rows = buildGraphRows({ avatarKey: () => '', commits: [commit('h', [])], refs: { ...noRefs, head: { name: 'main', hash: 'h' } }, wip: { staged: 1, changed: 0, untracked: 0 }, hasMore: false, showTags: true, showStashes: true }).rows
  assert.ok(focusSet(rows, 'h', null, true).has(WIP_HASH))
  assert.ok(!focusSet(rows, 'h', null, false).has(WIP_HASH))
})

test('lane keys let a focused branch keep its lane through rows that are dimmed', () => {
  const rows = fork()
  const lit = focusKeys(focusSet(rows, 'f2', 'm2', false))
  const geometry = { rowHeight: 28, laneWidth: 14, padding: 8 }
  const paths = rowPaths(geometry, rows[2]!.lane, lit)
  assert.ok(paths.some((path) => path.focus))
  assert.ok(paths.some((path) => !path.focus))
  assert.ok(rowPaths(geometry, rows[2]!.lane).every((path) => !path.focus))
})

test('every lane segment names the commit it heads for', () => {
  const layout = layoutGraph([{ hash: 'c', parents: ['b'], wip: false }, { hash: 'b', parents: [], wip: false }])
  assert.deepEqual(layout.rows[0]!.segments.map((segment) => segment.via), ['b'.slice(0, 10)])
})

test('dragging a branch is judged from the loaded commits', () => {
  const rows = fork()
  assert.deepEqual(relate(rows, 'm1', 'm2'), { kind: 'forward', count: 1 })
  assert.deepEqual(relate(rows, 'm2', 'm1'), { kind: 'back', count: 1 })
  assert.deepEqual(relate(rows, 'f2', 'm2'), { kind: 'diverged' })
  assert.deepEqual(relate(rows, 'f2', 'f2'), { kind: 'same' })
  assert.equal(relate(rows, 'f2', 'missing'), null)
})

test('first-parent view asks git for it and lays out one parent per commit', () => {
  const filter = { ...DEFAULT_PREFS.filter, firstParent: true }
  assert.ok(buildLogArgs(filter, 50).includes('--first-parent'))
  assert.ok(!buildLogArgs(DEFAULT_PREFS.filter, 50).includes('--first-parent'))
  const merged = [commit('m', ['a', 'b']), commit('a', ['base']), commit('base', [])]
  assert.equal(rowsOf(merged, noRefs, false)[0]!.lane.merge, true)
  assert.equal(rowsOf(merged, noRefs, true)[0]!.lane.merge, false)
})

test('the refs that reach a commit are sorted into branches, remotes and tags', () => {
  const found = parseContaining('refs/heads/main\nrefs/heads/feature/x\nrefs/remotes/origin/main\nrefs/remotes/origin/HEAD\nrefs/tags/v1\n')
  assert.deepEqual(found, { branches: ['main', 'feature/x'], remotes: ['origin/main'], tags: ['v1'] })
  assert.deepEqual(parseContaining(''), { branches: [], remotes: [], tags: [] })
})

test('name-rev answers are read as the branch the commit was written on', () => {
  assert.equal(branchOfRev('feature/x~3\n'), 'feature/x')
  assert.equal(branchOfRev('remotes/origin/main~1'), 'origin/main')
  assert.equal(branchOfRev('main^2~1'), null)
  assert.equal(branchOfRev('undefined'), null)
  assert.equal(branchOfRev(''), null)
})

test('the upstream state reads ahead, behind and gone', () => {
  assert.deepEqual(parseTrack('[ahead 2, behind 1]'), { ahead: 2, behind: 1, gone: false })
  assert.deepEqual(parseTrack('[gone]'), { ahead: 0, behind: 0, gone: true })
  assert.deepEqual(parseTrack(''), { ahead: 0, behind: 0, gone: false })
})

test('branch activity counts commits per two days, oldest first, and ignores older ones', () => {
  const counts = bucketActivity([NOW - 60, NOW - 120, NOW - 3 * DAY, NOW - 13 * DAY, NOW - 40 * DAY], NOW)
  assert.equal(counts.length, 7)
  assert.equal(counts.at(-1), 2)
  assert.equal(counts.at(-2), 1)
  assert.equal(counts[0], 1)
  assert.equal(counts.reduce((sum, count) => sum + count, 0), 4)
})

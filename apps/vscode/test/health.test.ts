import assert from 'node:assert/strict'
import { test } from 'node:test'
import { deletePrompt } from '../src/core/health/confirm.ts'
import { countFilters, visibleBranches } from '../src/core/health/filter.ts'
import { HEALTH_FORMAT, parseCounts, parseHealth } from '../src/core/health/parse.ts'
import { protectedReason } from '../src/core/health/protect.ts'
import type { DeleteItem } from '../src/core/model/health.ts'

const NOW = 1_800_000_000
const DAY = 86400
const line = (fullName: string, fields: Partial<{ upstream: string; track: string; worktree: string; days: number; author: string; head: string }> = {}): string =>
  [fullName, `h${fullName.length}`, fields.upstream ?? '', fields.track ?? '', fields.worktree ?? '', NOW - (fields.days ?? 1) * DAY, fields.author ?? 'Ada', fields.head ?? ' '].join('\x1f')

const OUTPUT = [
  line('refs/heads/main', { upstream: 'refs/remotes/origin/main', worktree: '/repo', head: '*' }),
  line('refs/heads/feature/done', { upstream: 'refs/remotes/origin/feature/done', days: 20 }),
  line('refs/heads/feature/squashed', { upstream: 'refs/remotes/origin/feature/squashed', track: '[gone]', days: 5 }),
  line('refs/heads/wip/local', { days: 200 }),
  line('refs/heads/in-tree', { worktree: '/elsewhere' }),
  line('refs/heads/release/2.7', { days: 40 }),
  line('refs/remotes/origin/HEAD'),
  line('refs/remotes/origin/main'),
  line('refs/remotes/origin/feature/done', { days: 20 }),
  line('refs/remotes/origin/old/idea', { days: 400 }),
].join('\n')

const MERGED = new Set(['refs/heads/main', 'refs/heads/feature/done', 'refs/heads/release/2.7', 'refs/remotes/origin/main', 'refs/remotes/origin/feature/done'])
const COUNTS = parseCounts(
  ['refs/heads/feature/squashed\x1f2 3', 'refs/heads/wip/local\x1f4 0', 'refs/remotes/origin/old/idea\x1f1 9', 'refs/heads/main\x1f0 0', 'junk', 'refs/heads/bad\x1fx y'].join('\n'),
)
const branches = parseHealth(OUTPUT, { remoteNames: ['origin'], merged: MERGED, counts: COUNTS, baseName: 'main', now: NOW })
const byName = (name: string) => branches.find((branch) => branch.name === name)!

test('HEALTH_FORMAT: one field per column the parser reads', () => {
  assert.equal(HEALTH_FORMAT.split('%1f').length, 8)
})

test('parseCounts: reads ahead and behind and skips lines that are not counts', () => {
  assert.deepEqual(COUNTS.get('refs/heads/feature/squashed'), { ahead: 2, behind: 3 })
  assert.equal(COUNTS.size, 4)
})

test('parseHealth: local and remote branches, without the remote HEAD', () => {
  assert.deepEqual(branches.map((branch) => branch.name), ['main', 'feature/done', 'feature/squashed', 'wip/local', 'in-tree', 'release/2.7', 'origin/main', 'origin/feature/done', 'origin/old/idea'])
  assert.equal(byName('origin/old/idea').remote, 'origin')
  assert.equal(byName('origin/old/idea').kind, 'remote')
  assert.equal(byName('feature/done').upstream, 'origin/feature/done')
})

test('parseHealth: merged, gone, stale and local-only', () => {
  assert.equal(byName('feature/done').merged, true)
  assert.equal(byName('feature/squashed').gone, true)
  assert.equal(byName('feature/squashed').merged, false)
  assert.equal(byName('feature/squashed').localOnly, true, 'a gone upstream holds nothing')
  assert.equal(byName('wip/local').localOnly, true)
  assert.equal(byName('wip/local').stale, true)
  assert.equal(byName('feature/done').stale, false)
  assert.equal(byName('feature/done').localOnly, false)
  assert.equal(byName('origin/old/idea').stale, true)
  assert.equal(byName('origin/old/idea').localOnly, false, 'remote branches are not local only')
})

test('parseHealth: counts, and null when git could not count', () => {
  assert.deepEqual([byName('wip/local').ahead, byName('wip/local').behind], [4, 0])
  assert.equal(byName('feature/done').ahead, null)
  const old = parseHealth(OUTPUT, { remoteNames: ['origin'], merged: MERGED, counts: null, baseName: 'main', now: NOW })
  assert.ok(old.every((branch) => branch.ahead === null && branch.behind === null))
})

test('parseHealth: a remote with a slash in its name is split the right way', () => {
  const text = line('refs/remotes/team/fork/topic')
  const [branch] = parseHealth(text, { remoteNames: ['team', 'team/fork'], merged: new Set(), counts: null, baseName: null, now: NOW })
  assert.equal(branch?.remote, 'team/fork')
})

test('protectedReason: current, worktree, main and release branches stay', () => {
  assert.equal(byName('main').protectedReason, 'Checked out here')
  assert.equal(byName('in-tree').protectedReason, 'Checked out in another worktree')
  assert.equal(byName('release/2.7').protectedReason, 'Release branch')
  assert.equal(byName('origin/main').protectedReason, 'Main branch')
  assert.equal(byName('feature/done').protectedReason, null)
  assert.equal(protectedReason({ name: 'develop', current: false, otherWorktree: false, baseName: 'main' }), 'Main branch')
  assert.equal(protectedReason({ name: 'trunk-fix', current: false, otherWorktree: false, baseName: 'main' }), null)
  assert.equal(protectedReason({ name: 'custom-base', current: false, otherWorktree: false, baseName: 'custom-base' }), 'Main branch')
})

test('visibleBranches: one kind at a time, oldest first, protected last, and the filter and search apply', () => {
  const local = visibleBranches(branches, { kind: 'branch', filter: 'all', query: '' }).map((branch) => branch.name)
  assert.deepEqual(local, ['wip/local', 'feature/done', 'feature/squashed', 'release/2.7', 'in-tree', 'main'])
})

test('visibleBranches: filters', () => {
  const names = (filter: Parameters<typeof visibleBranches>[1]['filter'], query = '') => visibleBranches(branches, { kind: 'branch', filter, query }).map((branch) => branch.name)
  assert.deepEqual(names('gone'), ['feature/squashed'])
  assert.deepEqual(names('stale'), ['wip/local'])
  assert.ok(names('merged').includes('feature/done') && !names('merged').includes('wip/local'))
  assert.ok(names('unmerged').includes('wip/local') && !names('unmerged').includes('feature/done'))
  assert.deepEqual(names('all', ' SQUASH '), ['feature/squashed'])
  assert.deepEqual(visibleBranches(branches, { kind: 'remote', filter: 'stale', query: '' }).map((branch) => branch.name), ['origin/old/idea'])
})

test('countFilters: counts each filter over the given branches', () => {
  const local = branches.filter((branch) => branch.kind === 'branch')
  assert.deepEqual(countFilters(local), { all: 6, merged: 3, gone: 1, stale: 1, unmerged: 3 })
})

const item = (name: string, unmerged: boolean, remote: string | null = null): DeleteItem => ({ name, hash: 'abc', remote, unmerged })

test('deletePrompt: merged branches get a plain question', () => {
  const prompt = deletePrompt([item('a', false), item('b', false)], 'origin/main')
  assert.equal(prompt.message, 'Delete 2 branches?')
  assert.equal(prompt.label, 'Delete')
  assert.match(prompt.detail, /- a\n- b\n\nTheir commits are all in origin\/main\./)
})

test('deletePrompt: unmerged branches are named and the button says anyway', () => {
  const prompt = deletePrompt([item('a', false), item('b', true)], 'origin/main')
  assert.equal(prompt.label, 'Delete anyway')
  assert.match(prompt.detail, /1 branch has commits that origin\/main does not have:\n- b/)
  assert.match(prompt.detail, /git branch <name> <hash>/)
})

test('deletePrompt: remote branches say so, and long lists are cut', () => {
  const many = Array.from({ length: 11 }, (_, i) => item(`origin/b${i}`, false, 'origin'))
  const prompt = deletePrompt(many, null)
  assert.equal(prompt.message, 'Delete 11 branches from origin?')
  assert.match(prompt.detail, /- and 3 more/)
  assert.match(prompt.detail, /removes the branches on the remote for everyone/)
  assert.match(deletePrompt([item('origin/x', true, 'origin')], 'main').detail, /may be lost/)
  assert.equal(deletePrompt([item('x', false)], null).message, 'Delete 1 branch?')
})

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readOperation } from '../../src/host/git/read-operation.ts'
import { readStatus } from '../../src/host/git/read-status.ts'
import { act, conflictingBranches, createFixture, ok, stoppedOnConflicts } from './harness.ts'
import type { Fixture } from './harness.ts'

const count = (fx: Fixture, ...args: string[]) => fx.git('rev-list', '--count', ...args).trim()
const head = (fx: Fixture) => fx.git('rev-parse', 'HEAD').trim()

function branchWithCommit(fx: Fixture, name: string, file: string): string {
  fx.git('checkout', '-q', '-b', name)
  const hash = fx.commit(file, `${name}\n`, `Commit on ${name}`)
  fx.git('checkout', '-q', 'main')
  return hash
}

test('merge: fast-forward, forced merge commit, and a cancelled picker changes nothing', async () => {
  const fx = createFixture()
  branchWithCommit(fx, 'one', 'one.txt')
  ok(await act(fx, { kind: 'merge', ref: 'one' }, { picks: [0] }))
  assert.equal(count(fx, '--merges', 'HEAD'), '0')
  branchWithCommit(fx, 'two', 'two.txt')
  ok(await act(fx, { kind: 'merge', ref: 'two' }, { picks: [1] }))
  assert.equal(count(fx, '--merges', 'HEAD'), '1')
  branchWithCommit(fx, 'three', 'three.txt')
  const before = head(fx)
  ok(await act(fx, { kind: 'merge', ref: 'three' }))
  assert.equal(head(fx), before)
})

test('merge with a mode from the dialog does not ask again and honours the mode', async () => {
  const fx = createFixture()
  branchWithCommit(fx, 'one', 'one.txt')
  const target = fx.git('rev-parse', 'one').trim()
  ok(await act(fx, { kind: 'merge', ref: 'one', mode: 'ff' }))
  assert.equal(head(fx), target)
  assert.equal(count(fx, '--merges', 'HEAD'), '0')
  branchWithCommit(fx, 'two', 'two.txt')
  ok(await act(fx, { kind: 'merge', ref: 'two', mode: 'no-ff' }))
  assert.equal(count(fx, '--merges', 'HEAD'), '1')
  const conflict = createFixture()
  conflictingBranches(conflict)
  stoppedOnConflicts(await act(conflict, { kind: 'merge', ref: 'topic', mode: 'ff' }))
  assert.equal(await readOperation(conflict.repo.git), 'merge')
})

test('merge conflicts stop with a clear message; continue needs a resolution, abort restores', async () => {
  const fx = createFixture()
  conflictingBranches(fx)
  stoppedOnConflicts(await act(fx, { kind: 'merge', ref: 'topic' }, { picks: [0] }))
  assert.equal(await readOperation(fx.repo.git), 'merge')
  assert.deepEqual((await readStatus(fx.repo.git)).conflicted.map((file) => file.path), ['story.txt'])
  assert.equal((await act(fx, { kind: 'continueOperation' })).ok, false)
  fx.write('story.txt', 'resolved\n')
  fx.git('add', '--', 'story.txt')
  ok(await act(fx, { kind: 'continueOperation' }))
  assert.equal(await readOperation(fx.repo.git), null)
  assert.equal(fx.git('rev-list', '--parents', '-n', '1', 'HEAD').trim().split(' ').length, 3)

  const again = createFixture()
  conflictingBranches(again)
  stoppedOnConflicts(await act(again, { kind: 'merge', ref: 'topic' }, { picks: [0] }))
  ok(await act(again, { kind: 'abortOperation' }, { confirm: [false] }))
  assert.equal(await readOperation(again.repo.git), 'merge')
  ok(await act(again, { kind: 'abortOperation' }, { confirm: [true] }))
  assert.equal(await readOperation(again.repo.git), null)
  assert.equal(again.git('status', '--porcelain').trim(), '')
})

test('rebase: a clean rebase makes history linear; conflicts can be continued or aborted', async () => {
  const fx = createFixture()
  branchWithCommit(fx, 'topic', 'topic.txt')
  fx.commit('main.txt', 'm\n', 'Main moves on')
  fx.git('checkout', '-q', 'topic')
  ok(await act(fx, { kind: 'rebase', onto: 'main' }, { confirm: [true] }))
  assert.equal(fx.git('merge-base', 'main', 'topic').trim(), fx.git('rev-parse', 'main').trim())

  const clash = createFixture()
  conflictingBranches(clash)
  clash.git('checkout', '-q', 'topic')
  stoppedOnConflicts(await act(clash, { kind: 'rebase', onto: 'main' }, { confirm: [true] }))
  assert.equal(await readOperation(clash.repo.git), 'rebase')
  clash.write('story.txt', 'resolved\n')
  clash.git('add', '--', 'story.txt')
  ok(await act(clash, { kind: 'continueOperation' }))
  assert.equal(await readOperation(clash.repo.git), null)
  assert.equal(clash.git('show', 'HEAD:story.txt'), 'resolved\n')

  const aborted = createFixture()
  conflictingBranches(aborted)
  aborted.git('checkout', '-q', 'topic')
  const before = head(aborted)
  stoppedOnConflicts(await act(aborted, { kind: 'rebase', onto: 'main' }, { confirm: [true] }))
  ok(await act(aborted, { kind: 'abortOperation' }, { confirm: [true] }))
  assert.equal(head(aborted), before)
})

test('cherry-pick: a plain commit, a merge commit against its first parent, and a conflict', async () => {
  const fx = createFixture()
  const picked = branchWithCommit(fx, 'other', 'x.txt')
  ok(await act(fx, { kind: 'cherryPick', hash: picked, merge: false }, { confirm: [true] }))
  assert.equal(fx.git('log', '-1', '--format=%s').trim(), 'Commit on other')

  const merged = createFixture()
  merged.git('branch', 'release')
  merged.commit('a.txt', 'a\n', 'On main')
  branchWithCommit(merged, 'feature', 'f.txt')
  merged.git('merge', '-q', '--no-ff', '-m', 'Merge feature', 'feature')
  merged.git('checkout', '-q', 'release')
  ok(await act(merged, { kind: 'cherryPick', hash: merged.git('rev-parse', 'main').trim(), merge: true }, { confirm: [true] }))
  assert.equal(merged.git('ls-tree', '--name-only', 'HEAD').split('\n').filter(Boolean).sort().join(), 'README.md,f.txt')

  const clash = createFixture()
  const { topic } = conflictingBranches(clash)
  stoppedOnConflicts(await act(clash, { kind: 'cherryPick', hash: topic, merge: false }, { confirm: [true] }))
  assert.equal(await readOperation(clash.repo.git), 'cherry-pick')
  clash.write('story.txt', 'resolved\n')
  clash.git('add', '--', 'story.txt')
  ok(await act(clash, { kind: 'continueOperation' }))
  assert.equal(await readOperation(clash.repo.git), null)
})

test('revert: a plain commit and a merge commit against its first parent', async () => {
  const fx = createFixture()
  const added = fx.commit('r.txt', 'r\n', 'Add r')
  ok(await act(fx, { kind: 'revert', hash: added, merge: false }, { confirm: [true] }))
  assert.match(fx.git('log', '-1', '--format=%s'), /^Revert "Add r"/)
  assert.equal(fx.git('ls-tree', '--name-only', 'HEAD').includes('r.txt'), false)

  const merged = createFixture()
  merged.commit('a.txt', 'a\n', 'On main')
  branchWithCommit(merged, 'feature', 'f.txt')
  merged.git('merge', '-q', '--no-ff', '-m', 'Merge feature', 'feature')
  ok(await act(merged, { kind: 'revert', hash: head(merged), merge: true }, { confirm: [true] }))
  assert.equal(merged.git('ls-tree', '--name-only', 'HEAD').includes('f.txt'), false)
})

test('reset: soft keeps the index, mixed keeps files, hard needs a confirmation', async () => {
  const fx = createFixture()
  const root = head(fx)
  fx.commit('a.txt', 'a\n', 'Add a')
  ok(await act(fx, { kind: 'reset', hash: root, mode: 'soft' }))
  assert.deepEqual([head(fx), fx.git('diff', '--cached', '--name-only').trim()], [root, 'a.txt'])
  fx.git('commit', '-q', '-m', 'Add a again')
  ok(await act(fx, { kind: 'reset', hash: root, mode: 'mixed' }))
  assert.deepEqual([fx.git('diff', '--cached', '--name-only').trim(), fx.git('status', '--porcelain').trim()], ['', '?? a.txt'])
  fx.git('add', '--', 'a.txt')
  fx.git('commit', '-q', '-m', 'Add a once more')
  const second = head(fx)
  ok(await act(fx, { kind: 'reset', hash: root, mode: 'hard' }, { confirm: [false] }))
  assert.equal(head(fx), second)
  ok(await act(fx, { kind: 'reset', hash: root, mode: 'hard' }, { confirm: [true] }))
  assert.deepEqual([head(fx), fx.git('status', '--porcelain').trim()], [root, ''])
})

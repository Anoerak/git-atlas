import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { readOperation } from '../../src/host/git/read-operation.ts'
import { readRebaseSource } from '../../src/host/git/read-rebase-source.ts'
import { readStatus } from '../../src/host/git/read-status.ts'
import { act, conflictingBranches, createFixture, ok, stoppedOnConflicts } from './harness.ts'
import { DEFAULTS, OPTIONS, head, rebaseFolder, run, step, subjects, topic } from './rebase-fixture.ts'
import { configStore } from './vscode-stub.ts'

test('rebaseRun: squash with a new message, drop and reword, in one run', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  const result = await run(fx, onto, [step(c1, 'pick', 'Add a and b\n\nBoth files.'), step(c2, 'squash'), step(c3, 'drop')])
  ok(result)
  assert.equal(result.message, 'Rebased 1 commit onto main.')
  assert.deepEqual(subjects(fx, 'main..topic'), ['Add a and b'])
  assert.match(fx.git('log', '-1', '--format=%b', 'topic'), /Both files\./)
  assert.equal(fx.git('merge-base', 'main', 'topic').trim(), onto)
  assert.deepEqual(fx.git('ls-tree', '--name-only', 'topic').trim().split('\n'), ['README.md', 'a.txt', 'b.txt', 'm.txt'])
  assert.equal(await readOperation(fx.repo.git), null)
  assert.equal(existsSync(rebaseFolder(fx)), false)
})

test('rebaseRun: a new order, and a reworded commit keeps its changes', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  ok(await run(fx, onto, [step(c3), step(c1, 'reword', 'Add a, renamed'), step(c2)]))
  assert.deepEqual(subjects(fx, 'main..topic'), ['Add b', 'Add a, renamed', 'Add c'])
  assert.equal(fx.git('status', '--porcelain'), '')
})

test('rebaseRun: Undo last action takes a finished rebase back to the old tip', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  ok(await run(fx, onto, [step(c1), step(c2, 'drop'), step(c3)]))
  assert.notEqual(head(fx), c3)
  ok(await act(fx, { kind: 'undo' }))
  assert.equal(head(fx), c3)
})

test('rebaseRun: autostash brings uncommitted changes back, and a backup branch keeps the old tip', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  fx.write('README.md', 'edited\n')
  const result = await run(fx, onto, [step(c1), step(c2), step(c3)], { autostash: true, backup: true })
  ok(result)
  assert.match(result.message!, /The old branch is kept as topic-before-rebase\./)
  assert.equal(fx.git('rev-parse', 'topic-before-rebase').trim(), c3)
  assert.equal(fx.git('show', ':README.md'), '# Harbor\n')
  assert.equal(fx.git('diff', '--name-only').trim(), 'README.md')
  assert.equal(fx.git('stash', 'list').trim(), '')
})

test('rebaseRun: a conflict stops it, the status says where, and Continue finishes it once resolved', async () => {
  const fx = createFixture()
  const { main } = conflictingBranches(fx)
  fx.git('checkout', '-q', 'topic')
  const topicTip = head(fx)
  const result = await run(fx, main, [step(topicTip)])
  stoppedOnConflicts(result)
  assert.equal(result.stopped, true)
  assert.equal(await readOperation(fx.repo.git), 'rebase')
  const status = await readStatus(fx.repo.git)
  assert.deepEqual(status.conflicted.map((file) => file.path), ['story.txt'])
  assert.deepEqual(
    [status.rebase?.step, status.rebase?.total, status.rebase?.reason, status.rebase?.branch, status.rebase?.onto, status.rebase?.stoppedSubject, status.rebase?.autostash],
    [1, 1, 'conflict', 'topic', 'main', 'Change story on topic', false],
  )
  assert.match((await readRebaseSource(fx.repo.git, 'main', DEFAULTS)).error!, /rebase is in progress/)
  assert.equal((await act(fx, { kind: 'continueOperation' })).ok, false)
  fx.write('story.txt', 'resolved\n')
  fx.git('add', '--', 'story.txt')
  ok(await act(fx, { kind: 'continueOperation' }))
  assert.equal(await readOperation(fx.repo.git), null)
  assert.equal(fx.git('show', 'topic:story.txt'), 'resolved\n')
  assert.equal(existsSync(rebaseFolder(fx)), false)
})

test('rebaseRun: Skip leaves the commit out, and Abort puts the branch and the stashed changes back', async () => {
  const skipped = createFixture()
  const first = conflictingBranches(skipped)
  skipped.git('checkout', '-q', 'topic')
  stoppedOnConflicts(await run(skipped, first.main, [step(head(skipped))]))
  ok(await act(skipped, { kind: 'skipOperation' }))
  assert.equal(await readOperation(skipped.repo.git), null)
  assert.equal(head(skipped), first.main)
  assert.equal(existsSync(rebaseFolder(skipped)), false)

  const aborted = createFixture()
  const second = conflictingBranches(aborted)
  aborted.git('checkout', '-q', 'topic')
  const before = head(aborted)
  aborted.write('README.md', 'edited\n')
  stoppedOnConflicts(await run(aborted, second.main, [step(before)]))
  assert.equal((await readStatus(aborted.repo.git)).rebase?.autostash, true)
  ok(await act(aborted, { kind: 'abortOperation' }))
  assert.equal(await readOperation(aborted.repo.git), null)
  assert.equal(head(aborted), before)
  assert.equal(aborted.git('diff', '--name-only').trim(), 'README.md')
  assert.equal(existsSync(rebaseFolder(aborted)), false)
})

test('rebaseRun: an edit step stops after the commit, and Continue goes on', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  const result = await run(fx, onto, [step(c1), step(c2, 'edit'), step(c3)])
  ok(result)
  assert.equal(result.stopped, true)
  assert.match(result.message!, /stopped to let you edit a commit/)
  const progress = (await readStatus(fx.repo.git)).rebase
  assert.deepEqual([progress?.step, progress?.total, progress?.reason], [2, 3, 'edit'])
  ok(await act(fx, { kind: 'continueOperation' }))
  assert.equal(await readOperation(fx.repo.git), null)
  assert.deepEqual(subjects(fx, 'main..topic'), ['Add c', 'Add b', 'Add a'])
})

test('rebaseRun: refuses a plan git would not understand, a stale plan and a second operation', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  assert.match((await run(fx, onto, [])).message!, /nothing to rebase/)
  assert.match((await run(fx, onto, [step('not-a-hash')])).message!, /line git would not understand/)
  assert.match((await run(fx, 'main', [step(c1)])).message!, /not a commit/)
  assert.match((await run(fx, onto, [step(c1)], OPTIONS, c1)).message!, /changed since the editor opened/)
  assert.equal(head(fx), c3)
  const other = createFixture()
  conflictingBranches(other)
  other.git('checkout', '-q', 'topic')
  stoppedOnConflicts(await run(other, other.git('rev-parse', 'main').trim(), [step(head(other))]))
  assert.match((await run(other, onto, [step(c2)])).message!, /rebase is in progress/)
})

test('push after a rewrite: needs a force push, which asks first and leases', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  fx.git('push', '-q', '-u', 'origin', 'topic')
  ok(await run(fx, onto, [step(c1), step(c2), step(c3, 'drop')]))
  configStore.global.delete('git.allowForcePush')
  const off = await act(fx, { kind: 'push' })
  assert.equal(off.ok, false)
  assert.match(off.message!, /Allow force push/)

  configStore.global.set('git.allowForcePush', true)
  // Saying no is a cancelled action, and the remote keeps the old branch.
  assert.deepEqual(await act(fx, { kind: 'push' }, { confirm: [false] }), { ok: true, message: null })
  assert.equal(fx.git('--git-dir', fx.remote, 'rev-parse', 'topic').trim(), c3)
  const pushed = await act(fx, { kind: 'push' }, { confirm: [true] })
  ok(pushed)
  assert.equal(pushed.message, 'Force pushed topic.')
  assert.equal(fx.git('--git-dir', fx.remote, 'rev-parse', 'topic').trim(), head(fx))
  configStore.global.delete('git.allowForcePush')
})

test('push after a rewrite: the lease refuses when somebody else pushed since, and a branch that only fell behind still says to pull', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  fx.git('push', '-q', '-u', 'origin', 'topic')
  ok(await run(fx, onto, [step(c1), step(c2), step(c3, 'drop')]))
  fx.git('clone', '-q', fx.remote, join(fx.root, 'mate'))
  fx.git('-C', join(fx.root, 'mate'), 'checkout', '-q', 'topic')
  fx.git('-C', join(fx.root, 'mate'), 'commit', '-q', '--allow-empty', '-m', 'Mate was here')
  fx.git('-C', join(fx.root, 'mate'), 'push', '-q', 'origin', 'topic')
  configStore.global.set('git.allowForcePush', true)
  const leased = await act(fx, { kind: 'push' }, { confirm: [true] })
  assert.equal(leased.ok, false)
  assert.equal(fx.git('--git-dir', fx.remote, 'log', '-1', '--format=%s', 'topic').trim(), 'Mate was here')
  configStore.global.delete('git.allowForcePush')

  const behind = createFixture()
  behind.commit('mine.txt', 'mine\n', 'My commit')
  behind.pushFromElsewhere('theirs.txt', 'theirs\n', 'Their commit')
  const result = await act(behind, { kind: 'push' })
  assert.equal(result.message, 'The remote has commits you do not have. Pull first, then push again.')
})

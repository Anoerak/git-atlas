import assert from 'node:assert/strict'
import { test } from 'node:test'
import { act, createFixture, ok, stoppedOnConflicts } from './harness.ts'

const MERGE = 0
const REBASE = 1

test('pull: a branch without an upstream says so instead of failing inside git', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'topic')
  const result = await act(fx, { kind: 'pull' })
  assert.equal(result.ok, false)
  assert.match(result.message ?? '', /topic has no upstream branch/)
})

test('pull: a detached HEAD is refused with a plain sentence', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '--detach')
  const result = await act(fx, { kind: 'pull' })
  assert.deepEqual([result.ok, result.message], [false, 'Check out a branch before pulling.'])
})

test('pull: local changes in the way show the reason from git, not "Failed to execute git"', async () => {
  const fx = createFixture()
  fx.pushFromElsewhere('README.md', '# Harbor, changed\n', 'Teammate edit')
  fx.write('README.md', '# Harbor, mine\n')
  const result = await act(fx, { kind: 'pull' })
  assert.equal(result.ok, false)
  assert.match(result.message ?? '', /would be overwritten by merge: README\.md/)
  assert.doesNotMatch(result.message ?? '', /Failed to execute git/)
})

test('pull: diverged branches ask how to combine them, and merging keeps both histories', async () => {
  const fx = createFixture()
  fx.commit('mine.txt', 'mine\n', 'My commit')
  fx.pushFromElsewhere('theirs.txt', 'theirs\n', 'Their commit')
  ok(await act(fx, { kind: 'pull' }, { picks: [MERGE] }))
  assert.equal(fx.git('rev-list', '--parents', '-1', 'HEAD').trim().split(' ').length, 3)
  assert.equal(fx.git('rev-list', '--count', 'HEAD..origin/main').trim(), '0')
})

test('pull: diverged branches can be rebased instead, which leaves a straight line', async () => {
  const fx = createFixture()
  fx.commit('mine.txt', 'mine\n', 'My commit')
  fx.pushFromElsewhere('theirs.txt', 'theirs\n', 'Their commit')
  ok(await act(fx, { kind: 'pull' }, { picks: [REBASE] }))
  assert.equal(fx.git('rev-list', '--parents', '-1', 'HEAD').trim().split(' ').length, 2)
  assert.equal(fx.git('log', '-2', '--format=%s').trim().split('\n').join(' | '), 'My commit | Their commit')
})

test('pull: dismissing the question changes nothing, and conflicts are reported as a stop', async () => {
  const fx = createFixture()
  fx.commit('story.txt', 'one\n', 'Add story')
  fx.git('push', '-q')
  fx.commit('story.txt', 'mine\n', 'Mine')
  fx.pushFromElsewhere('story.txt', 'theirs\n', 'Theirs')
  const before = fx.git('rev-parse', 'HEAD')
  ok(await act(fx, { kind: 'pull' }, { picks: [] }))
  assert.equal(fx.git('rev-parse', 'HEAD'), before)
  stoppedOnConflicts(await act(fx, { kind: 'pull' }, { picks: [MERGE] }))
})

test('push: a rejected push tells you to pull first', async () => {
  const fx = createFixture()
  fx.commit('mine.txt', 'mine\n', 'My commit')
  fx.pushFromElsewhere('theirs.txt', 'theirs\n', 'Their commit')
  const result = await act(fx, { kind: 'push' })
  assert.deepEqual([result.ok, result.message], [false, 'The remote has commits you do not have. Pull first, then push again.'])
})

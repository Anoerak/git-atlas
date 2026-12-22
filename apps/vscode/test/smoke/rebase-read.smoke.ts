import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DEFAULT_PREFS } from '../../src/core/model/repo.ts'
import type { PlanStep } from '../../src/core/model/rebase.ts'
import { checkRebase } from '../../src/host/git/check-rebase.ts'
import { readRebaseSource } from '../../src/host/git/read-rebase-source.ts'
import { handleRequest } from '../../src/host/session/handle-request.ts'
import type { HostServices } from '../../src/host/session/handle-request.ts'
import { PinsStore } from '../../src/host/session/pins-store.ts'
import { PrefsStore } from '../../src/host/session/prefs-store.ts'
import type { RepoRegistry } from '../../src/host/repos/repo-registry.ts'
import { createFixture, ok } from './harness.ts'
import { DEFAULTS, head, run, step, subjects, topic } from './rebase-fixture.ts'
import { fakePull } from '../pr/fake-pull.ts'

test('readRebaseSource: the branch commits newest first, with their size, above the base', async () => {
  const fx = createFixture()
  const { c1, c2, c3, onto } = topic(fx)
  const source = await readRebaseSource(fx.repo.git, 'main', DEFAULTS)
  assert.equal(source.error, null)
  assert.deepEqual([source.branch, source.label, source.base.hash, source.headHash], ['topic', 'main', onto, c3])
  assert.deepEqual(source.commits.map((commit) => commit.hash), [c3, c2, c1])
  assert.deepEqual(source.commits.map((commit) => commit.kind), ['pick', 'pick', 'pick'])
  assert.deepEqual([source.commits[0]!.files, source.commits[0]!.additions, source.commits[0]!.deletions], [1, 1, 0])
  assert.deepEqual([source.upstream, source.backupName, source.stashable, source.untracked, source.autoSquash], [null, 'topic-before-rebase', 0, 0, false])
})

test('readRebaseSource: says why the editor cannot open', async () => {
  const fx = createFixture()
  fx.git('branch', 'old')
  topic(fx)
  assert.match((await readRebaseSource(fx.repo.git, 'nothing-like-it', DEFAULTS)).error!, /not a commit/)
  assert.match((await readRebaseSource(fx.repo.git, 'topic', DEFAULTS)).error!, /already at topic/)
  fx.git('checkout', '-q', 'old')
  assert.match((await readRebaseSource(fx.repo.git, 'main', DEFAULTS)).error!, /old has no commit that main lacks/)
  fx.git('checkout', '-q', '--detach')
  assert.match((await readRebaseSource(fx.repo.git, 'main', DEFAULTS)).error!, /Check out a branch/)
})

test('readRebaseSource: a merge commit is a row git does not replay', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'topic')
  const c1 = fx.commit('a.txt', 'a\n', 'Add a')
  fx.git('checkout', '-q', 'main')
  fx.commit('m.txt', 'm\n', 'Main moves on')
  fx.git('checkout', '-q', 'topic')
  fx.git('merge', '-q', '--no-edit', 'main')
  const c2 = fx.commit('b.txt', 'b\n', 'Add b')
  const source = await readRebaseSource(fx.repo.git, 'main', DEFAULTS)
  assert.deepEqual(source.commits.map((commit) => [commit.subject, commit.kind]), [['Add b', 'pick'], ["Merge branch 'main' into topic", 'merge'], ['Add a', 'pick']])
  assert.deepEqual([source.commits[0]!.hash, source.commits[2]!.hash], [c2, c1])
})

test('readRebaseSource: a commit whose change the base already has under another hash is a row git does not replay', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'topic')
  const c1 = fx.commit('a.txt', 'a\n', 'Add a')
  const c2 = fx.commit('b.txt', 'b\n', 'Add b')
  fx.git('checkout', '-q', 'main')
  // Main has to move first: a cherry-pick onto the same parent in the same second would be the very same commit.
  fx.commit('m.txt', 'm\n', 'Main moves on')
  fx.git('cherry-pick', c1)
  fx.git('checkout', '-q', 'topic')
  const source = await readRebaseSource(fx.repo.git, 'main', DEFAULTS)
  assert.deepEqual(source.commits.map((commit) => [commit.subject, commit.kind]), [['Add b', 'pick'], ['Add a', 'upstream']])
  assert.deepEqual([source.commits[0]!.hash, source.commits[1]!.hash], [c2, c1])
  // Replaying the rest leaves the branch with the commit it still needs, on top of the base's copy of the other.
  ok(await run(fx, source.base.hash, [step(c2)]))
  assert.deepEqual(subjects(fx, 'main..topic'), ['Add b'])
})

test('readRebaseSource: counts what autostash would put away and finds a free backup name', async () => {
  const fx = createFixture()
  topic(fx)
  fx.git('branch', 'topic-before-rebase')
  fx.write('README.md', 'changed\n')
  fx.write('scratch.txt', 'new\n')
  const source = await readRebaseSource(fx.repo.git, 'main', DEFAULTS)
  assert.deepEqual([source.stashable, source.untracked, source.backupName], [1, 1, 'topic-before-rebase-2'])
})

test('checkRebase: replays the plan on a copy and says where it would stop, without touching the repository', async () => {
  const fx = createFixture()
  fx.commit('a.txt', '1\n', 'Add a')
  fx.git('checkout', '-q', '-b', 'topic')
  const c1 = fx.commit('a.txt', '2\n', 'Two')
  const c2 = fx.commit('a.txt', '3\n', 'Three')
  const onto = fx.git('rev-parse', 'main').trim()
  const refs = fx.git('for-each-ref')
  const states = async (steps: PlanStep[]) => (await checkRebase(fx.repo.git, onto, steps)).steps.map((item) => item.state)

  assert.deepEqual(await states([step(c1), step(c2)]), ['ok', 'ok'])
  assert.deepEqual(await states([step(c2), step(c1)]), ['conflict', 'unchecked'])
  assert.deepEqual(await states([step(c1, 'drop'), step(c2)]), ['skipped', 'conflict'])
  assert.deepEqual(await states([step(c1), step(c2, 'squash')]), ['ok', 'ok'])
  const stopped = await checkRebase(fx.repo.git, onto, [step(c2), step(c1)])
  assert.deepEqual(stopped.steps[0]!.files, ['a.txt'])
  assert.equal(stopped.supported, true)
  assert.equal(fx.git('for-each-ref'), refs)
  assert.equal(fx.git('status', '--porcelain'), '')
  assert.equal(head(fx), c2)
})

test('the rebase editor is told how the user lists files, since its page has no preferences of its own', async () => {
  const fx = createFixture()
  topic(fx)
  const values = new Map<string, unknown>()
  const state = { get: (key: string) => values.get(key), update: (key: string, value: unknown) => Promise.resolve(void values.set(key, value)) } as never
  const registry = { require: () => fx.repo } as unknown as RepoRegistry
  const prefs = new PrefsStore(state)
  const hosted: HostServices = { registry, prefs, pins: new PinsStore(state), pull: fakePull() }
  const ask = () => handleRequest(hosted, { id: 1, type: 'rebaseSource', params: { repo: fx.dir, onto: 'main' } }) as Promise<{ fileView: string; error: string | null; commits: unknown[] }>
  const before = await ask()
  assert.deepEqual([before.fileView, before.error, before.commits.length], ['list', null, 3])
  await prefs.setView({ ...DEFAULT_PREFS, fileView: 'tree' })
  assert.equal((await ask()).fileView, 'tree')
})

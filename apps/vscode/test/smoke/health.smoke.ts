import assert from 'node:assert/strict'
import { join } from 'node:path'
import { test } from 'node:test'
import type { DeleteItem, HealthData } from '../../src/core/model/health.ts'
import { readHealth } from '../../src/host/git/read-health.ts'
import { act, createFixture, ok } from './harness.ts'
import type { Fixture } from './harness.ts'

const DAY_MS = 86_400_000

// Commits dated in the past, so a branch can be stale.
function commitDaysAgo(fx: Fixture, days: number, path: string, message: string): void {
  process.env.GIT_COMMITTER_DATE = new Date(Date.now() - days * DAY_MS).toISOString()
  try {
    fx.commit(path, `${path}\n`, message)
  } finally {
    delete process.env.GIT_COMMITTER_DATE
  }
}

// main on the remote, and one branch of each kind a cleanup meets.
function build(): Fixture {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'feature/done')
  fx.commit('done.txt', 'done\n', 'Finish the feature')
  fx.git('checkout', '-q', '-b', 'feature/squashed')
  fx.commit('squashed.txt', 'squashed\n', 'Work that was squash merged')
  fx.git('push', '-q', '-u', 'origin', 'feature/squashed')
  fx.git('checkout', '-q', '-b', 'wip/local', 'main')
  fx.commit('wip.txt', 'wip\n', 'Unfinished idea')
  fx.git('checkout', '-q', 'main')
  fx.git('merge', '-q', '--no-ff', '-m', 'Merge feature/done', 'feature/done')
  fx.git('push', '-q', 'origin', 'main')
  // The pull request was merged and its branch deleted on the remote.
  fx.git('push', '-q', 'origin', ':feature/squashed')
  fx.git('fetch', '-q', '--prune')
  fx.git('checkout', '-q', '-b', 'old/idea')
  commitDaysAgo(fx, 200, 'idea.txt', 'An old idea')
  fx.git('push', '-q', '-u', 'origin', 'old/idea')
  fx.git('checkout', '-q', 'main')
  fx.git('branch', '-q', '-D', 'old/idea')
  fx.git('branch', 'release/2.7')
  fx.git('worktree', 'add', '-q', join(fx.root, 'tree'), '-b', 'in-tree')
  return fx
}

const find = (data: HealthData, name: string) => data.branches.find((branch) => branch.name === name)!

function itemsOf(data: HealthData, ...names: string[]): DeleteItem[] {
  return names.map((name) => {
    const branch = find(data, name)
    return { name, hash: branch.hash, remote: branch.remote, unmerged: !branch.merged }
  })
}

const exists = (fx: Fixture, ref: string) => fx.git('for-each-ref', ref).trim() !== ''

test('health: every branch is classified against the remote main branch', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  assert.equal(data.base, 'origin/main')
  const flags = (name: string) => {
    const branch = find(data, name)
    return { merged: branch.merged, gone: branch.gone, stale: branch.stale, localOnly: branch.localOnly, protectedReason: branch.protectedReason }
  }
  assert.deepEqual(flags('feature/done'), { merged: true, gone: false, stale: false, localOnly: false, protectedReason: null })
  assert.deepEqual(flags('feature/squashed'), { merged: false, gone: true, stale: false, localOnly: true, protectedReason: null })
  assert.deepEqual(flags('wip/local'), { merged: false, gone: false, stale: false, localOnly: true, protectedReason: null })
  assert.deepEqual(flags('origin/old/idea'), { merged: false, gone: false, stale: true, localOnly: false, protectedReason: null })
  assert.equal(find(data, 'main').protectedReason, 'Checked out here')
  assert.equal(find(data, 'in-tree').protectedReason, 'Checked out in another worktree')
  assert.equal(find(data, 'release/2.7').protectedReason, 'Release branch')
  assert.equal(find(data, 'origin/main').protectedReason, 'Main branch')
  assert.ok(!data.branches.some((branch) => branch.name === 'origin/HEAD'))
})

test('health: counts are against the base', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  assert.equal(find(data, 'feature/done').ahead, 0)
  assert.equal(find(data, 'wip/local').ahead, 1)
  assert.equal(find(data, 'wip/local').behind, 2, 'the merge of feature/done and its commit')
  assert.equal(find(data, 'origin/old/idea').ahead, 1)
})

test('health: the base is the one asked for, then the remote default, and a repository with no commits has none', async () => {
  const fx = build()
  assert.equal((await readHealth(fx.repo.git, 'feature/done')).base, 'feature/done')
  assert.equal((await readHealth(fx.repo.git, 'no-such-ref')).base, 'origin/main')
  fx.git('remote', 'set-head', 'origin', 'main')
  assert.equal((await readHealth(fx.repo.git, null)).base, 'origin/main')
  const empty = await readHealth(createFixture(false).repo.git, null)
  assert.deepEqual({ base: empty.base, count: empty.branches.length }, { base: null, count: 0 })
})

test('health: a branch merged into the chosen base is merged, whatever main says', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, 'wip/local')
  assert.equal(find(data, 'wip/local').protectedReason, 'Main branch', 'the base is never offered for deletion')
  assert.equal(find(data, 'feature/done').merged, false)
})

test('delete: merged branches go after one question, and the commits stay in main', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'feature/done'), base: data.base }, { confirm: [true] })
  ok(result)
  assert.equal(result.message, 'Deleted 1 branch.')
  assert.equal(exists(fx, 'refs/heads/feature/done'), false)
  assert.match(fx.git('log', '--format=%s', '-3'), /Finish the feature/)
})

test('delete: an unmerged branch is deleted on a yes, and where it was is reported', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  const hash = find(data, 'wip/local').hash
  const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'wip/local', 'feature/squashed'), base: data.base }, { confirm: [true] })
  ok(result)
  assert.match(result.message ?? '', /^Deleted 2 branches\. To bring one back: wip\/local was at [0-9a-f]{7}, feature\/squashed was at [0-9a-f]{7}\.$/)
  assert.equal(exists(fx, 'refs/heads/wip/local'), false)
  fx.git('branch', 'wip/restored', hash)
  assert.equal(fx.git('log', '-1', '--format=%s', 'wip/restored').trim(), 'Unfinished idea')
})

test('delete: a no leaves everything as it was and says nothing', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'feature/done'), base: data.base }, { confirm: [false] })
  assert.deepEqual(result, { ok: true, message: null })
  assert.equal(exists(fx, 'refs/heads/feature/done'), true)
})

test('delete: the checked out branch, main and release branches are refused before anything is asked', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  for (const name of ['main', 'release/2.7', 'origin/main']) {
    const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'feature/done', name), base: data.base }, { confirm: [true] })
    assert.equal(result.ok, false, name)
    assert.match(result.message ?? '', /^Nothing was deleted\./, name)
  }
  assert.equal(exists(fx, 'refs/heads/feature/done'), true, 'a refusal deletes none of the batch')
  assert.equal(exists(fx, 'refs/heads/release/2.7'), true)
  assert.equal(fx.git('ls-remote', '--heads', 'origin', 'main').trim() !== '', true)
})

test('delete: a branch that moved since the list was read is kept, and the rest still go', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  const items = itemsOf(data, 'feature/done', 'wip/local')
  fx.git('checkout', '-q', 'wip/local')
  fx.commit('more.txt', 'more\n', 'A commit made after the list was read')
  fx.git('checkout', '-q', 'main')
  const result = await act(fx, { kind: 'deleteBranches', items, base: data.base }, { confirm: [true] })
  assert.equal(result.ok, false)
  assert.match(result.message ?? '', /^Deleted 1 of 2\. wip\/local: it has new commits since the list was read\./)
  assert.equal(exists(fx, 'refs/heads/wip/local'), true)
  assert.equal(exists(fx, 'refs/heads/feature/done'), false)
})

test('delete: a branch another worktree has checked out is reported by git, not deleted', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'in-tree'), base: data.base }, { confirm: [true] })
  assert.equal(result.ok, false)
  assert.match(result.message ?? '', /in-tree: .*worktree/)
  assert.equal(exists(fx, 'refs/heads/in-tree'), true)
})

test('delete: a remote branch is removed on the remote and its remote-tracking ref with it', async () => {
  const fx = build()
  const data = await readHealth(fx.repo.git, null)
  assert.notEqual(fx.git('ls-remote', '--heads', 'origin', 'old/idea').trim(), '')
  const result = await act(fx, { kind: 'deleteBranches', items: itemsOf(data, 'origin/old/idea'), base: data.base }, { confirm: [true] })
  ok(result)
  assert.equal(fx.git('ls-remote', '--heads', 'origin', 'old/idea').trim(), '')
  assert.equal(exists(fx, 'refs/remotes/origin/old/idea'), false)
})

test('delete: nothing selected is an error, not a question', async () => {
  const fx = build()
  const result = await act(fx, { kind: 'deleteBranches', items: [], base: null })
  assert.deepEqual(result, { ok: false, message: 'No branches are selected.' })
})

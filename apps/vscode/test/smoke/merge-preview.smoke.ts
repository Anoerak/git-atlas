import assert from 'node:assert/strict'
import { test } from 'node:test'
import { locateCommit } from '../../src/host/git/locate-commit.ts'
import { readGraph } from '../../src/host/git/read-graph.ts'
import { readMergePreview } from '../../src/host/git/read-merge-preview.ts'
import { readNotes } from '../../src/host/git/read-notes.ts'
import { act, conflictingBranches, createFixture } from './harness.ts'
import { buildRichHistory } from './rich-history.ts'

const ALL = { branches: 'all' as const, remotes: true, tags: true, stashes: true }

test('merge preview: names the conflicting file and leaves the repository untouched', async () => {
  const fx = createFixture()
  const { main } = conflictingBranches(fx)
  const before = fx.git('status', '--porcelain=v1') + fx.git('rev-parse', 'HEAD') + fx.git('for-each-ref')
  const preview = await readMergePreview(fx.repo.git, 'HEAD', 'topic')
  assert.deepEqual(preview.conflicts, ['story.txt'])
  assert.equal(preview.supported, true)
  assert.equal(preview.fastForward, false)
  assert.equal(preview.error, null)
  assert.equal(preview.incomingCount, 1)
  assert.equal(preview.incoming.length, 1)
  assert.equal(preview.files, 1)
  assert.equal(fx.git('status', '--porcelain=v1') + fx.git('rev-parse', 'HEAD') + fx.git('for-each-ref'), before)
  assert.equal(fx.git('rev-parse', 'HEAD').trim(), main)
})

test('merge preview: a clean merge, a fast-forward and nothing to merge', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'side')
  fx.commit('side.txt', 'side\n', 'Add side')
  fx.git('checkout', '-q', 'main')
  fx.commit('main.txt', 'main\n', 'Add main')
  const clean = await readMergePreview(fx.repo.git, 'main', 'side')
  assert.deepEqual([clean.conflicts, clean.fastForward, clean.incomingCount, clean.files, clean.additions, clean.deletions], [[], false, 1, 1, 1, 0])
  fx.git('checkout', '-q', 'side')
  fx.git('reset', '-q', '--hard', 'HEAD~1')
  fx.git('checkout', '-q', 'main')
  fx.git('branch', '-f', 'ahead', 'main')
  fx.git('checkout', '-q', 'ahead')
  fx.commit('more.txt', 'more\n', 'Add more')
  const forward = await readMergePreview(fx.repo.git, 'main', 'ahead')
  assert.deepEqual([forward.fastForward, forward.conflicts, forward.incomingCount], [true, [], 1])
  const nothing = await readMergePreview(fx.repo.git, 'ahead', 'main')
  assert.equal(nothing.incomingCount, 0)
})

test('merge preview: reports which uncommitted files the merge would also change', async () => {
  const fx = createFixture()
  conflictingBranches(fx)
  fx.write('story.txt', 'local edit\n')
  fx.write('other.txt', 'untouched by the merge\n')
  const preview = await readMergePreview(fx.repo.git, 'HEAD', 'topic')
  assert.deepEqual(preview.overlap, ['story.txt'])
  assert.equal(preview.uncommitted, 2)
})

test('merge preview: unrelated histories come back as an error, not as a conflict', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '--orphan', 'island')
  fx.git('rm', '-rfq', '.')
  fx.commit('island.txt', 'alone\n', 'Island root')
  fx.git('checkout', '-q', 'main')
  const preview = await readMergePreview(fx.repo.git, 'main', 'island')
  assert.deepEqual(preview.conflicts, [])
  assert.match(preview.error ?? '', /unrelated|related/i)
})

test('release notes: the commits between two refs, newest first, with their bodies', async () => {
  const { fx } = buildRichHistory()
  fx.git('commit', '-q', '--allow-empty', '-m', 'Tail commit', '-m', 'A body line')
  const notes = await readNotes(fx.repo.git, 'v1', 'main')
  assert.deepEqual(notes.commits.map((commit) => commit.subject), ['Tail commit', 'Move readme', 'Merge branch feature', 'Add feature'])
  assert.equal(notes.commits[0]!.body, 'A body line')
  assert.equal(notes.truncated, false)
  assert.equal(notes.commits[2]!.parents.length, 2)
})

test('locate: the position matches the order of the graph rows, and a hidden commit is -1', async () => {
  const { fx, hashes } = buildRichHistory()
  const graph = await readGraph(fx.repo.git, ALL, 50)
  const listed = graph.rows.filter((row) => !row.wip)
  for (const [index, row] of listed.entries()) assert.equal(await locateCommit(fx.repo.git, ALL, row.hash), index)
  assert.equal(await locateCommit(fx.repo.git, { ...ALL, branches: ['feature'] }, hashes.docs), -1)
})

test('merge preview: staged changes are reported, and git refuses a merge commit while they exist', async () => {
  const fx = createFixture()
  fx.git('checkout', '-q', '-b', 'side')
  fx.commit('side.txt', 'side\n', 'Add side')
  fx.git('checkout', '-q', 'main')
  fx.commit('main.txt', 'main\n', 'Add main')
  fx.write('unrelated.txt', 'x\n')
  fx.git('add', '--', 'unrelated.txt')
  const preview = await readMergePreview(fx.repo.git, 'HEAD', 'side')
  assert.deepEqual(preview.staged, ['unrelated.txt'])
  assert.deepEqual(preview.overlap, [])
  assert.equal(preview.fastForward, false)
  const refused = await act(fx, { kind: 'merge', ref: 'side', mode: 'no-ff' })
  assert.equal(refused.ok, false)
  assert.match(refused.message ?? '', /would be overwritten by merge: unrelated\.txt/)
})

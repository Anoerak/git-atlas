import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { ChangeStatus, FileChange } from '../src/core/model/status.ts'
import { discardTarget } from '../src/core/protocol/discard-target.ts'

const file = (status: ChangeStatus, oldPath: string | null = null): FileChange => ({ path: 'b.txt', oldPath, status, additions: null, deletions: null })

test('discardTarget: A, R and C in Changes are new files, and only R has an old name to restore', () => {
  const target = (change: FileChange) => [discardTarget(change, false).added, discardTarget(change, false).oldPath]
  assert.deepEqual(target(file('A')), [true, null])
  assert.deepEqual(target(file('R', 'a.txt')), [true, 'a.txt'])
  assert.deepEqual(target(file('C', 'a.txt')), [true, null])
  // Renamed in the index and edited since: the change is to the content alone.
  assert.deepEqual(target(file('M', 'a.txt')), [false, null])
  assert.deepEqual(target(file('D')), [false, null])
})

test('discardTarget: an untracked file is only untracked', () => {
  assert.deepEqual(discardTarget(file('U'), true), { path: 'b.txt', untracked: true, added: false, oldPath: null })
})

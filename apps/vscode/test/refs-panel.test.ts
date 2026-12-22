import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DEFAULT_PREFS } from '../src/core/model/repo.ts'
import { refsCollapsed } from '../src/core/model/refs-panel.ts'

test('refsCollapsed: with no choice the list follows the width', () => {
  assert.equal(refsCollapsed(null, true), false)
  assert.equal(refsCollapsed(null, false), true)
})

test('refsCollapsed: an explicit choice wins over the width, both ways', () => {
  assert.equal(refsCollapsed(true, true), true)
  assert.equal(refsCollapsed(false, false), false)
})

test('a workspace saved before this setting existed starts automatic', () => {
  assert.equal(DEFAULT_PREFS.refsCollapsed, null)
  const saved: Partial<typeof DEFAULT_PREFS> = { repo: 'x' }
  assert.equal({ ...DEFAULT_PREFS, ...saved }.refsCollapsed, null)
})

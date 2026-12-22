import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mapWithLimit } from '../../src/core/pr/github/concurrency.ts'

const tick = (): Promise<void> => new Promise((resolve) => setImmediate(resolve))

test('results keep the input order', async () => {
  const results = await mapWithLimit([3, 1, 2], 2, async (value) => {
    await tick()
    return value * 10
  })
  assert.deepEqual(results, [30, 10, 20])
})

test('never runs more than the limit at once', async () => {
  let active = 0
  let peak = 0
  await mapWithLimit(Array.from({ length: 12 }, (_, index) => index), 4, async () => {
    active += 1
    peak = Math.max(peak, active)
    await tick()
    active -= 1
  })
  assert.equal(peak, 4)
})

test('after a failure no new work starts and the first error is thrown', async () => {
  const started: number[] = []
  await assert.rejects(
    mapWithLimit([1, 2, 3, 4, 5, 6], 1, async (value) => {
      started.push(value)
      if (value === 2) throw new Error('boom')
    }),
    /boom/,
  )
  assert.deepEqual(started, [1, 2])
})

test('an empty input resolves to an empty list', async () => {
  assert.deepEqual(await mapWithLimit([], 4, async () => 1), [])
})

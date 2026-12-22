import assert from 'node:assert/strict'
import { test } from 'node:test'
import { middleShorten } from '../src/core/format/shorten.ts'

const BRANCH = 'mk/feature/dashboard/#128_report-api-query-service-refactor'

test('a text that already fits is returned as it is', () => {
  assert.equal(middleShorten('main', 4), 'main')
  assert.equal(middleShorten('main', 40), 'main')
})

test('a long name keeps its start and a longer end around one ellipsis', () => {
  const short = middleShorten(BRANCH, 30)
  assert.equal(short.length, 31)
  assert.equal([...short].filter((char) => char === '…').length, 1)
  assert.ok(short.startsWith('mk/feature/d'))
  assert.ok(short.endsWith('query-service-refactor'.slice(-18)))
  assert.ok(short.indexOf('…') < short.length - short.indexOf('…') - 1)
})

test('each step of keep makes the result one character longer, so a fit can be searched for', () => {
  const lengths = [1, 2, 3, 10, 40].map((keep) => middleShorten(BRANCH, keep).length)
  assert.deepEqual(lengths, [2, 3, 4, 11, 41])
})

test('the smallest result is an ellipsis and the last character', () => {
  assert.equal(middleShorten(BRANCH, 1), '…r')
  assert.equal(middleShorten(BRANCH, 0), '…r')
})

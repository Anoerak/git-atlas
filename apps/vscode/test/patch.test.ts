import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parsePatch, splitRows } from '../src/core/diff/parse-patch.ts'

const PATCH = ['@@ -1,5 +1,6 @@ function a()', ' keep', '-old one', '-old two', '+new one', '+new two', '+new three', ' tail', '', '@@ -20,2 +21,2 @@', ' x', '-y', '+z', '\\ No newline at end of file'].join('\n')

test('a patch becomes hunks with the line numbers of the old and the new file', () => {
  const { hunks, truncated } = parsePatch(PATCH)
  assert.equal(truncated, false)
  assert.equal(hunks.length, 2)
  assert.equal(hunks[0]!.header, '@@ -1,5 +1,6 @@ function a()')
  assert.deepEqual(
    hunks[0]!.lines.map((line) => [line.kind, line.oldNo, line.newNo, line.text]),
    [
      ['context', 1, 1, 'keep'],
      ['del', 2, undefined, 'old one'],
      ['del', 3, undefined, 'old two'],
      ['add', undefined, 2, 'new one'],
      ['add', undefined, 3, 'new two'],
      ['add', undefined, 4, 'new three'],
      ['context', 4, 5, 'tail'],
      ['context', 5, 6, ''],
    ],
  )
  assert.deepEqual(hunks[1]!.lines.map((line) => [line.kind, line.oldNo, line.newNo]), [['context', 20, 21], ['del', 21, undefined], ['add', undefined, 22]])
})

test('the end of file marker and a newline at the end are not lines of the file', () => {
  const lines = parsePatch('@@ -1 +1 @@\n-a\n+b\n\\ No newline at end of file\n').hunks[0]!.lines
  assert.deepEqual(lines.map((line) => line.kind), ['del', 'add'])
})

test('nothing in front of the first hunk is read as a line, and an empty patch has no hunks', () => {
  assert.deepEqual(parsePatch('diff --git a/x b/x\nindex 1..2\n').hunks, [])
  assert.deepEqual(parsePatch('').hunks, [])
})

test('a patch longer than the limit stops there and says so', () => {
  const long = `@@ -1,10 +1,10 @@\n${Array.from({ length: 10 }, (_, at) => `+line ${at}`).join('\n')}`
  const result = parsePatch(long, 4)
  assert.equal(result.truncated, true)
  assert.equal(result.hunks[0]!.lines.length, 4)
})

test('side by side pairs a run of removed lines with the added ones, line by line', () => {
  const rows = splitRows(parsePatch(PATCH).hunks[0]!.lines)
  assert.deepEqual(
    rows.map((row) => [row.left?.text, row.right?.text]),
    [
      ['keep', 'keep'],
      ['old one', 'new one'],
      ['old two', 'new two'],
      [undefined, 'new three'],
      ['tail', 'tail'],
      ['', ''],
    ],
  )
})

test('side by side leaves the opposite side empty for a pure addition or removal', () => {
  const added = splitRows(parsePatch('@@ -1 +1,2 @@\n a\n+b').hunks[0]!.lines)
  assert.deepEqual(added.map((row) => [row.left?.text, row.right?.text]), [['a', 'a'], [undefined, 'b']])
  const removed = splitRows(parsePatch('@@ -1,2 +1 @@\n a\n-b').hunks[0]!.lines)
  assert.deepEqual(removed.map((row) => [row.left?.text, row.right?.text]), [['a', 'a'], ['b', undefined]])
})

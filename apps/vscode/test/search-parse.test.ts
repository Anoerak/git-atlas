import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parseNameMatches, parsePatchMatches } from '../src/core/git/parse-matches.ts'
import { parseConflicts } from '../src/core/git/parse-merge-tree.ts'
import { parseLogWithBody } from '../src/core/git/parse-log.ts'
import { bodySnippet } from '../src/core/search/hits.ts'
import type { SearchQuery } from '../src/core/model/search.ts'

const F = '\x1f'
const H1 = 'a'.repeat(40)
const H2 = 'b'.repeat(40)
const TREE = 'c'.repeat(40)
const has = (needle: string) => (line: string) => line.includes(needle)

test('log records keep the body after the subject', () => {
  const [commit] = parseLogWithBody(`${H1}${F}${H2}${F}Ada${F}a@b${F}10${F}Subject${F}First line\n\nSecond paragraph\n\0`)
  assert.equal(commit!.subject, 'Subject')
  assert.equal(commit!.body, 'First line\n\nSecond paragraph')
  assert.equal(parseLogWithBody(`${H1}${F}${F}Ada${F}a@b${F}10${F}Only a subject${F}\0`)[0]!.body, '')
})

test('a patch gives the first matching changed line per file, up to three files', () => {
  const patch = [
    `\x01${H1}`,
    'diff --git a/src/limit.ts b/src/limit.ts',
    '--- a/src/limit.ts',
    '+++ b/src/limit.ts',
    '@@ -1,2 +1,2 @@',
    '-const old = 1',
    '+const limiter = 2',
    '+const limiter2 = 3',
    'diff --git a/gone.ts b/gone.ts',
    'deleted file mode 100644',
    '--- a/gone.ts',
    '+++ /dev/null',
    '@@ -1 +0,0 @@',
    '-limiter removed',
    `\x01${H2}`,
    'diff --git a/x.ts b/x.ts',
    '--- a/x.ts',
    '+++ b/x.ts',
    '@@ -1 +1 @@',
    '+nothing here',
  ].join('\n')
  const found = parsePatchMatches(patch, has('limiter'))
  assert.deepEqual(found.get(H1), [
    { path: 'src/limit.ts', line: '+const limiter = 2' },
    { path: 'gone.ts', line: '-limiter removed' },
  ])
  assert.equal(found.has(H2), false)
})

test('a diff header line is never mistaken for a changed line', () => {
  const patch = [`\x01${H1}`, 'diff --git a/a.ts b/a.ts', '--- a/a.ts', '+++ b/a.ts', '@@ -1 +1 @@', '+x'].join('\n')
  assert.equal(parsePatchMatches(patch, has('a.ts')).size, 0)
})

test('file names are collected per commit and capped', () => {
  const names = [`\x01${H1}`, '', 'a.ts', 'b.ts', 'c.ts', 'd.ts', `\x01${H2}`, '', 'z.ts'].join('\n')
  const found = parseNameMatches(names)
  assert.deepEqual(found.get(H1)!.map((match) => match.path), ['a.ts', 'b.ts', 'c.ts'])
  assert.deepEqual(found.get(H2), [{ path: 'z.ts', line: null }])
})

test('merge-tree output: tree only is clean, paths after it are conflicts, anything else is an error', () => {
  assert.deepEqual(parseConflicts(`${TREE}\0`), [])
  assert.deepEqual(parseConflicts(`${TREE}\0openapi/harbor.yaml\0src/config.ts\0`), ['openapi/harbor.yaml', 'src/config.ts'])
  assert.equal(parseConflicts(''), null)
  assert.equal(parseConflicts('merge-tree: nonexistent - not something we can merge'), null)
})

test('a message hit shows the body line that matched only when the subject did not', () => {
  const query = { text: 'rollback', mode: 'message', matchCase: false, regex: false } as SearchQuery
  const commit = { hash: H1, parents: [], authorName: 'A', authorEmail: '', authorTime: 0, subject: 'Tune limiter', body: 'Because\nA rollback is safe\nbye' }
  assert.equal(bodySnippet(commit, query), 'A rollback is safe')
  assert.equal(bodySnippet({ ...commit, subject: 'Rollback limiter' }, query), null)
  assert.equal(bodySnippet(commit, { ...query, mode: 'author' }), null)
})

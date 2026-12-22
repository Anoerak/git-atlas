import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { SearchQuery } from '../../src/core/model/search.ts'
import { readSearch } from '../../src/host/git/read-search.ts'
import { buildRichHistory } from './rich-history.ts'

const SCOPE = { branches: 'all' as const, remotes: true, tags: true, stashes: true }
const query = (extra: Partial<SearchQuery>): SearchQuery => ({
  text: '',
  mode: 'message',
  matchCase: false,
  regex: false,
  author: null,
  range: 'any',
  path: null,
  scope: SCOPE,
  ...extra,
})
const subjects = (result: { hits: { subject: string }[] }) => result.hits.map((hit) => hit.subject)

test('search: a message search covers the whole history and counts it', async () => {
  const { fx } = buildRichHistory()
  const result = await readSearch(fx.repo.git, query({ text: 'ADD' }))
  assert.deepEqual(subjects(result), ['Add docs', 'Add feature'])
  assert.equal(result.scanned, 5)
  assert.equal(result.truncated, false)
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'ADD', matchCase: true }))), [])
})

test('search: regular expressions work and a broken one is reported, not thrown', async () => {
  const { fx } = buildRichHistory()
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: '^Add (docs|feature)$', regex: true }))), ['Add docs', 'Add feature'])
  const broken = await readSearch(fx.repo.git, query({ text: '(', regex: true }))
  assert.deepEqual(broken.hits, [])
  assert.match(broken.error ?? '', /\S/)
})

test('search: author, date range and path narrow the result together', async () => {
  const { fx } = buildRichHistory()
  assert.equal((await readSearch(fx.repo.git, query({ text: 'ada', mode: 'author' }))).hits.length, 5)
  assert.equal((await readSearch(fx.repo.git, query({ text: 'nobody', mode: 'author' }))).hits.length, 0)
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'Add', author: 'ada', range: 'week', path: 'docs' }))), ['Add docs'])
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'Add', author: 'nobody' }))), [])
})

test('search: a content search finds the commit that added the text and the line that matched', async () => {
  const { fx } = buildRichHistory()
  const result = await readSearch(fx.repo.git, query({ text: 'guide', mode: 'content' }))
  assert.deepEqual(subjects(result), ['Add docs'])
  assert.deepEqual(result.hits[0]!.matches, [{ path: 'docs/guide.md', line: '+guide' }])
  const exact = await readSearch(fx.repo.git, query({ text: 'Harbor', mode: 'content', matchCase: true }))
  assert.ok(subjects(exact).includes('Initial commit'))
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'harbor', mode: 'content', matchCase: true }))), [])
})

test('search: a content search treats characters such as ( and . literally unless regex is on', async () => {
  const { fx } = buildRichHistory()
  fx.commit('calc.ts', 'sum(a.b)\n', 'Add calc')
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'sum(a.b)', mode: 'content' }))), ['Add calc'])
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'a.b', mode: 'content' }))), ['Add calc'])
  fx.commit('calc2.ts', 'sumXaXb\n', 'Add calc2')
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'a.b)', mode: 'content' }))), ['Add calc'])
})

test('search: a file search lists the matching files, ignoring case', async () => {
  const { fx } = buildRichHistory()
  const result = await readSearch(fx.repo.git, query({ text: 'GUIDE', mode: 'file' }))
  assert.deepEqual(subjects(result), ['Add docs'])
  assert.deepEqual(result.hits[0]!.matches, [{ path: 'docs/guide.md', line: null }])
  assert.deepEqual(subjects(await readSearch(fx.repo.git, query({ text: 'GUIDE', mode: 'file', matchCase: true }))), [])
})

test('search: a hash search takes a prefix of four or more characters and only finds reachable commits', async () => {
  const { fx, hashes } = buildRichHistory()
  const found = await readSearch(fx.repo.git, query({ text: hashes.docs.slice(0, 8).toUpperCase(), mode: 'hash' }))
  assert.deepEqual(subjects(found), ['Add docs'])
  assert.equal((await readSearch(fx.repo.git, query({ text: hashes.docs.slice(0, 3), mode: 'hash' }))).hits.length, 0)
  assert.equal((await readSearch(fx.repo.git, query({ text: 'not-hex', mode: 'hash' }))).hits.length, 0)
  const lost = fx.git('commit-tree', '-m', 'Dangling', `${hashes.docs}^{tree}`).trim()
  assert.equal((await readSearch(fx.repo.git, query({ text: lost.slice(0, 10), mode: 'hash' }))).hits.length, 0)
})

test('search: results are capped and say so', async () => {
  const { fx } = buildRichHistory()
  for (let index = 0; index < 205; index += 1) fx.git('commit', '-q', '--allow-empty', '-m', `Bulk ${index}`)
  const result = await readSearch(fx.repo.git, query({ text: 'Bulk' }))
  assert.equal(result.hits.length, 200)
  assert.equal(result.truncated, true)
})

test('search: an empty query finds nothing and a message hit carries the body line that matched', async () => {
  const { fx } = buildRichHistory()
  assert.deepEqual((await readSearch(fx.repo.git, query({ text: '  ' }))).hits, [])
  fx.git('commit', '-q', '--allow-empty', '-m', 'Tune limits', '-m', 'Because of the rollback plan\nsecond line')
  const [hit] = (await readSearch(fx.repo.git, query({ text: 'rollback' }))).hits
  assert.equal(hit!.subject, 'Tune limits')
  assert.equal(hit!.snippet, 'Because of the rollback plan')
})

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildMatchArgs, buildSearchArgs, matchArgs, pathspecs } from '../src/core/git/search-args.ts'
import { matchRanges } from '../src/core/format/highlight.ts'
import type { SearchQuery } from '../src/core/model/search.ts'

const SCOPE = { branches: 'all' as const, remotes: true, tags: true, stashes: true }
const query = (extra: Partial<SearchQuery> = {}): SearchQuery => ({
  text: 'rate limit',
  mode: 'message',
  matchCase: false,
  regex: false,
  author: null,
  range: 'any',
  path: null,
  scope: SCOPE,
  ...extra,
})

test('a message search greps the whole history of every branch, remote and tag', () => {
  const args = buildSearchArgs(query(), 200)
  assert.ok(args.includes('--grep=rate limit'))
  assert.ok(args.includes('--max-count=201'))
  assert.ok(args.includes('--fixed-strings') && args.includes('--regexp-ignore-case'))
  assert.deepEqual(args.slice(args.indexOf('--branches')), ['--branches', '--remotes', '--tags', 'HEAD', '--'])
  assert.ok(!args.includes('--all'))
})

test('case and regex switches change the flags and nothing else', () => {
  const args = buildSearchArgs(query({ matchCase: true, regex: true }), 10)
  assert.ok(args.includes('--extended-regexp'))
  assert.ok(!args.includes('--regexp-ignore-case') && !args.includes('--fixed-strings'))
})

test('the author filter narrows other modes and is the query in author mode', () => {
  assert.ok(buildSearchArgs(query({ author: 'mira' }), 10).includes('--author=mira'))
  const own = buildSearchArgs(query({ mode: 'author', text: 'mira', author: 'ignored' }), 10)
  assert.deepEqual(own.filter((arg) => arg.startsWith('--author')), ['--author=mira'])
})

test('date ranges become --since and a path becomes a pathspec', () => {
  const args = buildSearchArgs(query({ range: 'year', path: 'openapi/' }), 10)
  assert.ok(args.includes('--since=12.months.ago'))
  assert.deepEqual(args.slice(args.indexOf('--') + 1), ['openapi/'])
})

test('content search uses -S for an exact, case-sensitive string and -G otherwise', () => {
  assert.deepEqual(matchArgs(query({ mode: 'content', matchCase: true })), ['-Srate limit'])
  assert.deepEqual(matchArgs(query({ mode: 'content', text: 'a.b(c)' })), ['-Ga\\.b\\(c\\)'])
  assert.deepEqual(matchArgs(query({ mode: 'content', text: 'a+b', regex: true })), ['-Ga+b'])
})

test('a file search matches the name anywhere and escapes glob characters', () => {
  assert.deepEqual(pathspecs(query({ mode: 'file', text: 'rate[1].ts' })), [':(icase)*rate\\[1].ts*'])
  assert.deepEqual(pathspecs(query({ mode: 'file', text: 'x*', matchCase: true })), [':(glob)*x\\**'])
})

test('the second pass walks only the hits and keeps the same content filter', () => {
  const content = buildMatchArgs(query({ mode: 'content', text: 'limiter' }), ['h1', 'h2'])
  assert.ok(content.includes('-p') && content.includes('-U0') && content.includes('--no-walk=unsorted'))
  assert.deepEqual(content.slice(content.indexOf('h1')), ['h1', 'h2', '--'])
  const files = buildMatchArgs(query({ mode: 'file', text: 'rate' }), ['h1'])
  assert.ok(files.includes('--name-only'))
})

test('highlight ranges follow the case and regex switches', () => {
  const base = { text: 'rate', regex: false, matchCase: false, mode: 'message' as const }
  assert.deepEqual(matchRanges('Rate the rate', base), [[0, 4], [9, 13]])
  assert.deepEqual(matchRanges('Rate the rate', { ...base, matchCase: true }), [[9, 13]])
  assert.deepEqual(matchRanges('a.b axb', { ...base, text: 'a.b' }), [[0, 3]])
  assert.deepEqual(matchRanges('a.b axb', { ...base, text: 'a.b', regex: true }), [[0, 3], [4, 7]])
  assert.deepEqual(matchRanges('anything', { ...base, text: '(', regex: true }), [])
  assert.deepEqual(matchRanges('anything', { ...base, text: '' }), [])
})

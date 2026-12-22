import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildRepoSet, isValidSlug } from '../../src/core/pr/repos/repo-set.ts'

test('the set is the union of explicit and detected repos', () => {
  const set = buildRepoSet({ explicit: ['acme/meadow-cli'], detected: ['acme/quill-docs', 'acme/copper-ui'], excludePatterns: [] })
  assert.deepEqual(
    set.repos.map((repo) => repo.slug),
    ['acme/copper-ui', 'acme/meadow-cli', 'acme/quill-docs'],
  )
})

test('a repo found by both sources appears once with both origins', () => {
  const set = buildRepoSet({ explicit: ['acme/quill-docs'], detected: ['Acme/QUILL-DOCS'], excludePatterns: [] })
  assert.equal(set.repos.length, 1)
  assert.equal(set.repos[0]?.slug, 'acme/quill-docs')
  assert.deepEqual(set.repos[0]?.origins, ['explicit', 'detected'])
})

test('excludeRepos removes detected and explicit repos, globs included', () => {
  const set = buildRepoSet({
    explicit: ['acme/legacy-tools'],
    detected: ['acme/quill-docs', 'acme/old-archive'],
    excludePatterns: ['acme/legacy-*', 'acme/*-archive'],
  })
  assert.deepEqual(
    set.repos.map((repo) => repo.slug),
    ['acme/quill-docs'],
  )
  assert.deepEqual(set.excluded.sort(), ['acme/legacy-tools', 'acme/old-archive'])
})

test('invalid entries are reported and left out', () => {
  const set = buildRepoSet({ explicit: ['quill-docs', 'acme/quill-docs', 'a/b/c', ''], detected: [], excludePatterns: [] })
  assert.deepEqual(
    set.repos.map((repo) => repo.slug),
    ['acme/quill-docs'],
  )
  assert.deepEqual(set.invalid, ['quill-docs', 'a/b/c', ''])
})

test('empty input gives an empty set', () => {
  assert.deepEqual(buildRepoSet({ explicit: [], detected: [], excludePatterns: [] }), { repos: [], excluded: [], invalid: [] })
})

test('isValidSlug accepts owner/name only', () => {
  assert.equal(isValidSlug('acme/my.repo_1-x'), true)
  assert.equal(isValidSlug('acme'), false)
  assert.equal(isValidSlug('acme/app/extra'), false)
  assert.equal(isValidSlug('acme/ app'), false)
})

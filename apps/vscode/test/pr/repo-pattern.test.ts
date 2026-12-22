import assert from 'node:assert/strict'
import { test } from 'node:test'
import { isExcluded, matchesRepoPattern } from '../../src/core/pr/repos/repo-pattern.ts'

test('an exact slug matches regardless of case', () => {
  assert.equal(matchesRepoPattern('acme/app', 'acme/app'), true)
  assert.equal(matchesRepoPattern('Acme/App', 'acme/app'), true)
  assert.equal(matchesRepoPattern('acme/app', 'acme/other'), false)
})

test('a star matches inside one segment', () => {
  assert.equal(matchesRepoPattern('acme/old-archive', 'acme/*-archive'), true)
  assert.equal(matchesRepoPattern('acme/old-archive', 'acme/*'), true)
  assert.equal(matchesRepoPattern('other/old-archive', 'acme/*'), false)
  assert.equal(matchesRepoPattern('acme/app', '*/*'), true)
})

test('a star does not cross the slash', () => {
  assert.equal(matchesRepoPattern('acme/app', '*'), false)
})

test('regex characters in a pattern are literal', () => {
  assert.equal(matchesRepoPattern('acme/my.repo', 'acme/my.repo'), true)
  assert.equal(matchesRepoPattern('acme/myxrepo', 'acme/my.repo'), false)
  assert.equal(matchesRepoPattern('acme/a+b', 'acme/a+b'), true)
})

test('isExcluded checks every pattern', () => {
  assert.equal(isExcluded('acme/legacy-api', ['acme/other', 'acme/legacy-*']), true)
  assert.equal(isExcluded('acme/app', ['acme/legacy-*']), false)
  assert.equal(isExcluded('acme/app', []), false)
})

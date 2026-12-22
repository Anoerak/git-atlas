import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildFetchKey } from '../../src/core/pr/repos/fetch-key.ts'

const key = (slugs: string[], orgs: string[] = [], excludes: string[] = [], host = 'github.com'): string =>
  buildFetchKey(host, slugs, orgs, excludes)

test('order and letter case do not change the key', () => {
  assert.equal(key(['Acme/App', 'acme/api']), key(['acme/api', 'ACME/app']))
})

test('a different repository, organization, exclusion or host changes the key', () => {
  const base = key(['acme/app'], ['acme'], ['acme/*-old'])
  assert.notEqual(base, key(['acme/app', 'acme/api'], ['acme'], ['acme/*-old']))
  assert.notEqual(base, key(['acme/app'], [], ['acme/*-old']))
  assert.notEqual(base, key(['acme/app'], ['acme'], []))
  assert.notEqual(base, key(['acme/app'], ['acme'], ['acme/*-old'], 'tenant.ghe.com'))
})

test('the groups cannot be confused with each other', () => {
  assert.notEqual(key(['acme/app'], []), key([], ['acme/app']))
})

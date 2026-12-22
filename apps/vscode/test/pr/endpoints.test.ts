import assert from 'node:assert/strict'
import { test } from 'node:test'
import { authProviderId, chooseHost, graphqlEndpoint, normalizeHost, restEndpoint } from '../../src/core/pr/github/endpoints.ts'

test('normalizeHost accepts hosts and URLs', () => {
  assert.equal(normalizeHost('github.com'), 'github.com')
  assert.equal(normalizeHost('https://Tenant.GHE.com/'), 'tenant.ghe.com')
  assert.equal(normalizeHost('  https://ghe.example.com/some/path '), 'ghe.example.com')
  assert.equal(normalizeHost(''), '')
})

test('the host setting wins, then github-enterprise.uri, then github.com', () => {
  assert.equal(chooseHost('github.com', 'https://tenant.ghe.com'), 'github.com')
  assert.equal(chooseHost('', 'https://tenant.ghe.com'), 'tenant.ghe.com')
  assert.equal(chooseHost('', ''), 'github.com')
})

test('github.com uses the github auth provider, other hosts the enterprise one', () => {
  assert.equal(authProviderId('github.com'), 'github')
  assert.equal(authProviderId('tenant.ghe.com'), 'github-enterprise')
})

test('the GraphQL endpoint depends on the kind of host', () => {
  assert.equal(graphqlEndpoint('github.com'), 'https://api.github.com/graphql')
  assert.equal(graphqlEndpoint('tenant.ghe.com'), 'https://api.tenant.ghe.com/graphql')
  assert.equal(graphqlEndpoint('ghe.example.com'), 'https://ghe.example.com/api/graphql')
})

test('the REST endpoint follows the same rules', () => {
  assert.equal(restEndpoint('github.com'), 'https://api.github.com')
  assert.equal(restEndpoint('tenant.ghe.com'), 'https://api.tenant.ghe.com')
  assert.equal(restEndpoint('ghe.example.com'), 'https://ghe.example.com/api/v3')
})

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { avatarKey } from '../src/host/git/avatar-key.ts'

// The SHA-256 of Gravatar's documentation example address.
const DOCS_EXAMPLE = 'a919f0e9932ec2c866cf67ec327efb57b47ff3085acd375529af076d1ac56f27'

test('the avatar key is the SHA-256 of the trimmed, lower-cased address', () => {
  assert.equal(avatarKey('beau@dentedreality.com.au'), DOCS_EXAMPLE)
  assert.equal(avatarKey('  Beau@DentedReality.com.au '), DOCS_EXAMPLE)
  assert.match(avatarKey('ada@example.com'), /^[0-9a-f]{64}$/)
})

test('an address that cannot have a picture gets no key, so nothing is requested', () => {
  assert.equal(avatarKey(''), '')
  assert.equal(avatarKey('   '), '')
  assert.equal(avatarKey('unknown'), '')
})

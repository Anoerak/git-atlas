import assert from 'node:assert/strict'
import { test } from 'node:test'
import { AuthError, GitHubError, NetworkError, RateLimitError, SamlError } from '../../src/core/pr/github/errors.ts'
import { describeFailure } from '../../src/core/pr/github/failure-notice.ts'
import { normalizeSettings } from '../../src/core/pr/model/settings.ts'

test('empty input gives the documented defaults', () => {
  assert.deepEqual(normalizeSettings({}), {
    repos: [],
    excludeRepos: [],
    orgs: [],
    autoDetect: true,
    autoDetectAllRemotes: false,
    host: '',
    sections: ['mine', 'review', 'waiting', 'drafts', 'old'],
    staleDays: 30,
    refreshIntervalMinutes: 5,
    showAuthor: 'review',
    statusBar: true,
    ignoreBots: false,
    notificationsEnabled: true,
    notifyEnabled: false,
    notifyEvents: ['reviewRequested', 'checksFailing', 'changesRequested', 'unreadNotification'],
  })
})

test('lists are trimmed and cleaned', () => {
  const settings = normalizeSettings({ repos: [' acme/app ', 3, '', 'acme/quill-docs'], orgs: ['acme'] })
  assert.deepEqual(settings.repos, ['acme/app', 'acme/quill-docs'])
  assert.deepEqual(settings.orgs, ['acme'])
})

test('sections can be reordered and hidden, unknown ids and duplicates are dropped', () => {
  const settings = normalizeSettings({ sections: ['review', 'mine', 'nope', 'review'] })
  assert.deepEqual(settings.sections, ['review', 'mine'])
})

test('numbers are clamped', () => {
  assert.equal(normalizeSettings({ staleDays: 0 }).staleDays, 1)
  assert.equal(normalizeSettings({ staleDays: 'x' }).staleDays, 30)
  assert.equal(normalizeSettings({ refreshIntervalMinutes: 0 }).refreshIntervalMinutes, 0)
  assert.equal(normalizeSettings({ refreshIntervalMinutes: -4 }).refreshIntervalMinutes, 0)
  assert.equal(normalizeSettings({ refreshIntervalMinutes: 2.9 }).refreshIntervalMinutes, 2)
})

test('showAuthor falls back to review for unknown values', () => {
  assert.equal(normalizeSettings({ showAuthor: 'always' }).showAuthor, 'always')
  assert.equal(normalizeSettings({ showAuthor: 'never' }).showAuthor, 'never')
  assert.equal(normalizeSettings({ showAuthor: 'sometimes' }).showAuthor, 'review')
})

const SINCE = new Date(2026, 10, 18, 9, 5)

test('a sign-in problem points at the sign-in command', () => {
  const notice = describeFailure(new AuthError('x'), undefined)
  assert.equal(notice.level, 'error')
  assert.match(notice.text, /Sign In to GitHub/)
})

test('rate limits say when the next attempt happens', () => {
  const notice = describeFailure(new RateLimitError('x', new Date(2026, 10, 18, 11, 45)), SINCE)
  assert.match(notice.text, /Retrying after 11:45/)
  assert.match(notice.text, /Stale since 09:05/)
})

test('offline shows since when the data is stale', () => {
  const notice = describeFailure(new NetworkError('Network error: fetch failed'), SINCE)
  assert.match(notice.text, /Cannot reach GitHub/)
  assert.match(notice.text, /Stale since 09:05/)
})

test('other errors show their message', () => {
  assert.match(describeFailure(new GitHubError('Field x missing'), undefined).text, /Field x missing/)
  assert.doesNotMatch(describeFailure(new GitHubError('boom'), undefined).text, /Stale since/)
})

test('a SAML block names the command that fixes it and carries a code for the UI', () => {
  const notice = describeFailure(new SamlError('x'), SINCE)
  assert.equal(notice.level, 'error')
  assert.equal(notice.code, 'saml')
  assert.match(notice.text, /SAML single sign-on/)
  assert.match(notice.text, /Sign In Again/)
  assert.match(notice.text, /Stale since 09:05/)
  assert.equal(describeFailure(new AuthError('x'), undefined).code, undefined)
})

test('the notifications pane can be turned off', () => {
  assert.equal(normalizeSettings({}).notificationsEnabled, true)
  assert.equal(normalizeSettings({ notificationsEnabled: false }).notificationsEnabled, false)
})

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { planImport } from '../../src/core/pr/import/overview-import.ts'
import { inboxRowMenu } from '../../src/core/pr/view/inbox-menu.ts'
import type { InboxItem } from '../../src/core/pr/view/inbox-page.ts'
import { prOfRef, prsByBranch } from '../../src/core/pr/view/branch-prs.ts'
import { prRowMenu } from '../../src/core/pr/view/pr-menu.ts'
import type { PrRow, PrSection } from '../../src/core/pr/view/pr-page.ts'
import { applyScope, filterText, matchesText } from '../../src/core/pr/view/pr-scope.ts'
import { DEFAULT_PR_SORT, nextSort, sortSections } from '../../src/core/pr/view/pr-sort.ts'
import { toPrSettings } from '../../src/core/pr/view/settings-map.ts'
import { DEFAULT_SETTINGS } from '../../src/core/model/settings.ts'

function row(overrides: Partial<PrRow> = {}): PrRow {
  const number = overrides.number ?? 1
  return {
    id: `https://example.ghe.com/acme/app/pull/${number}`, repo: 'acme/app', repoLabel: 'app', number, title: `Title ${number}`, url: `https://example.ghe.com/acme/app/pull/${number}`, author: 'sam', branch: `feature/${number}`,
    isCrossRepository: false, state: 'open', checks: 'success', checkCounts: null, review: 'none', mergeable: 'mergeable', labels: [], createdAt: '2026-11-10T10:00:00Z', updatedAt: '2026-11-18T08:00:00Z', needsAttention: false,
    showAuthor: false, repoId: 'repo-a', age: '2h', openedAge: '8d', tooltip: '', ...overrides,
  }
}

const section = (id: PrSection['id'], rows: PrRow[]): PrSection => ({ id, title: id, rows })

test('the navigation scopes pick rows from the sections', () => {
  const sections = [section('mine', [row({ number: 1 }), row({ number: 2, needsAttention: true })]), section('review', [row({ number: 3 })]), section('drafts', [row({ number: 4 })]), section('waiting', [row({ number: 5 })])]
  const numbers = (scope: Parameters<typeof applyScope>[1]) => applyScope(sections, scope).flatMap((item) => item.rows.map((found) => found.number))
  assert.deepEqual(numbers('need'), [2, 3])
  assert.deepEqual(numbers('mine'), [1, 2, 5])
  assert.deepEqual(numbers('drafts'), [4])
  assert.deepEqual(numbers('all'), [1, 2, 3, 4, 5])
  assert.deepEqual(applyScope(sections, 'drafts').map((item) => item.id), ['drafts'])
})

test('the text filter needs every word, in the title, repository, number, author or branch', () => {
  const found = row({ number: 12, title: 'Fix the cache', author: 'robin' })
  assert.equal(matchesText(found, 'cache robin'), true)
  assert.equal(matchesText(found, '#12'), true)
  assert.equal(matchesText(found, 'cache nobody'), false)
  assert.equal(matchesText(found, '   '), true)
  assert.deepEqual(filterText([section('mine', [found, row({ number: 2 })])], 'cache').flatMap((item) => item.rows).length, 1)
  assert.deepEqual(filterText([section('mine', [row()])], 'zzz'), [])
})

test('sorting keeps the sections where they are and orders each one', () => {
  const sections = [section('mine', [row({ number: 1, title: 'b', updatedAt: '2026-11-18T08:00:00Z' }), row({ number: 2, title: 'a', updatedAt: '2026-11-18T09:00:00Z' })])]
  assert.deepEqual(sortSections(sections, DEFAULT_PR_SORT)[0]?.rows.map((item) => item.number), [2, 1])
  assert.deepEqual(sortSections(sections, { key: 'title', dir: 'asc' })[0]?.rows.map((item) => item.number), [2, 1])
  assert.deepEqual(sortSections(sections, { key: 'number', dir: 'asc' })[0]?.rows.map((item) => item.number), [1, 2])
  const red = row({ number: 3, checks: 'failure' })
  assert.deepEqual(sortSections([section('mine', [row({ number: 4 }), red])], { key: 'checks', dir: 'asc' })[0]?.rows[0]?.number, 3)
})

test('a click on a column flips the same one and starts another one the natural way', () => {
  assert.deepEqual(nextSort({ key: 'updated', dir: 'desc' }, 'updated'), { key: 'updated', dir: 'asc' })
  assert.deepEqual(nextSort({ key: 'updated', dir: 'desc' }, 'title'), { key: 'title', dir: 'asc' })
  assert.deepEqual(nextSort({ key: 'title', dir: 'asc' }, 'updated'), { key: 'updated', dir: 'desc' })
})

test('the branch of a pull request finds its chip, for the local branch and its remote copy', () => {
  const rows = [row({ number: 1, branch: 'feature/x' }), row({ number: 2, branch: 'feature/fork', isCrossRepository: true }), row({ number: 3, branch: 'feature/y', repoId: 'repo-b' }), row({ number: 4, branch: 'feature/x', updatedAt: '2026-11-19T08:00:00Z' })]
  const map = prsByBranch(rows, 'repo-a')
  assert.deepEqual([...map.keys()], ['feature/x'])
  assert.equal(map.get('feature/x')?.number, 4)
  assert.equal(prOfRef(map, 'feature/x', 'branch')?.number, 4)
  assert.equal(prOfRef(map, 'origin/feature/x', 'remote')?.number, 4)
  assert.equal(prOfRef(map, 'feature/x', 'head')?.number, 4)
  assert.equal(prOfRef(map, 'feature/z', 'branch'), undefined)
  assert.equal(prsByBranch(rows, null).size, 0)
})

test('the right-click menu of a pull request greys out what needs the repository here', () => {
  const here = prRowMenu(row())
  assert.equal(here.find((item) => item.label === 'Show in graph')?.disabled, false)
  const away = prRowMenu(row({ repoId: null }))
  assert.equal(away.find((item) => item.label === 'Show in graph')?.disabled, true)
  assert.equal(away.find((item) => item.label.startsWith('Check out'))?.disabled, true)
  assert.equal(away.find((item) => item.label === 'Open pull request')?.disabled, undefined)
  const fork = prRowMenu(row({ isCrossRepository: true }))
  assert.equal(fork.find((item) => item.label.startsWith('Check out'))?.disabled, true)
  assert.deepEqual(here.find((item) => item.label === 'Only this author')?.command, { type: 'pr-only', facet: 'authors', value: 'sam' })
  assert.deepEqual(here.find((item) => item.label === 'Copy reference')?.command, { type: 'copy', text: 'acme/app#1' })
})

test('the menu of a notification cannot mark a read one as read again', () => {
  const item: InboxItem = { id: '9', unread: false, reason: 'mention', reasonText: 'mentioned you', title: 't', subjectType: 'Issue', typeText: 'issue', kind: 'issue', repo: 'acme/app', repoLabel: 'app', number: 3, webUrl: 'https://example.ghe.com/acme/app/issues/3', updatedAt: '', age: '1h', repoId: null }
  assert.equal(inboxRowMenu(item).find((entry) => entry.label === 'Mark as read')?.disabled, true)
  assert.equal(inboxRowMenu({ ...item, unread: true }).find((entry) => entry.label === 'Mark as read')?.disabled, false)
})

test('the pull request code reads its options from the Git Atlas settings', () => {
  const settings = toPrSettings({ ...DEFAULT_SETTINGS, prRepos: ['a/b'], prStale: 12, toasts: true, inboxEnabled: false, prAuthor: 'always' })
  assert.deepEqual(settings.repos, ['a/b'])
  assert.equal(settings.staleDays, 12)
  assert.equal(settings.notifyEnabled, true)
  assert.equal(settings.notificationsEnabled, false)
  assert.equal(settings.showAuthor, 'always')
})

test('importing from PR Overview copies a level only where Git Atlas holds nothing of its own', () => {
  const held = (global: unknown, workspace: unknown = undefined) => ({ global, workspace })
  const steps = planImport(
    { repos: held(['a/b'], ['c/d']), staleDays: held(10), host: held(undefined), 'notify.enabled': held(true) },
    { 'pullRequests.repos': held(undefined, ['own/one']), 'pullRequests.staleDays': held(undefined) },
  )
  assert.deepEqual(steps, [
    { option: 'pullRequests.repos', level: 'global', value: ['a/b'] },
    { option: 'pullRequests.staleDays', level: 'global', value: 10 },
    { option: 'alerts.toasts', level: 'global', value: true },
  ])
})

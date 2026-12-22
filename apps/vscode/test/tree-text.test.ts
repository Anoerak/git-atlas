import assert from 'node:assert/strict'
import { test } from 'node:test'
import { commitMenu, NO_FACTS } from '../src/core/menu/commit-menu.ts'
import type { MenuItem } from '../src/core/menu/types.ts'
import type { MovePlan } from '../src/core/model/move.ts'
import type { PickPlan } from '../src/core/model/pick.ts'
import { sanitizeChange, normalizeSettings } from '../src/core/settings/normalize.ts'
import { DEFAULT_SETTINGS } from '../src/core/model/settings.ts'
import { checkoutHint, confirmLabel as pickConfirm, conflictExplain, conflictHeading, pickMessage, stayHint } from '../src/core/tree/pick-text.ts'
import { checkoutRow, confirmLabel as moveConfirm, headline, isBlocked, listHeading, upstreamRow } from '../src/core/tree/move-text.ts'
import { buildWhere } from '../src/core/tree/where.ts'
import type { WhereFacts } from '../src/core/tree/where.ts'

const DAY = 86_400
const NOW_MS = Date.UTC(2026, 11, 16, 12)
const NOW = NOW_MS / 1000
const info = (hash: string, subject: string, ago: number) => ({ hash, subject, author: 'Dana Whitfield', time: NOW - ago * DAY })

const facts = (change: Partial<WhereFacts> = {}): WhereFacts => ({
  commit: info('8d3c5b2aaaa', 'Fix off-by-one on the page boundary', 5),
  base: 'main',
  inBase: true,
  direct: false,
  writtenOn: 'fix/pagination-offset',
  merge: info('a71d35eaaaa', 'Merge pull request #412 from lumen-labs/fix/pagination-offset', 4),
  reached: [{ branch: 'feature/rate-limiter', via: info('b02e4c1aaaa', "Merge branch 'main' into feature/rate-limiter", 2) }],
  have: ['main', 'feature/rate-limiter'],
  missing: ['release/2.7'],
  tags: [],
  latestTag: { name: 'v2.8.0-rc.1', time: NOW - 9 * DAY },
  ...change,
})

test('where tells the journey of a commit that was merged by a pull request', () => {
  const data = buildWhere(facts(), NOW_MS)
  assert.deepEqual(data.steps.map((step) => step.strong), ['Written', 'Merged into main', 'Reached feature/rate-limiter', 'Not in a release yet'])
  assert.equal(data.steps[0]!.chip, 'fix/pagination-offset')
  assert.equal(data.steps[1]!.rest, ' by pull request #412')
  assert.equal(data.steps[2]!.rest, ' when main was merged in')
  assert.equal(data.stats.pullRequest, 412)
  assert.equal(data.stats.branches, 2)
  assert.ok(data.steps[3]!.pending)
  assert.ok(data.steps[3]!.detail.includes('v2.8.0-rc.1') && data.steps[3]!.detail.includes('next release from main'))
})

test('a commit made straight on the main branch has no merge step', () => {
  const data = buildWhere(facts({ direct: true, merge: null, reached: [] }), NOW_MS)
  assert.deepEqual(data.steps.map((step) => step.strong), ['Committed', 'Not in a release yet'])
  assert.equal(data.steps[0]!.chip, 'main')
})

test('the first tag that carries a commit ends the journey, and a repository without tags says so', () => {
  const released = buildWhere(facts({ tags: [{ name: 'v2.8.0', time: NOW - DAY }] }), NOW_MS)
  assert.equal(released.steps.at(-1)!.strong, 'First released in v2.8.0')
  assert.ok(!released.steps.at(-1)!.pending)
  assert.equal(released.stats.tags, 1)
  const untagged = buildWhere(facts({ latestTag: null }), NOW_MS)
  assert.equal(untagged.steps.at(-1)!.detail, 'This repository has no tags.')
})

test('a commit that is not on the main branch yet says that no release has it', () => {
  const data = buildWhere(facts({ inBase: false, merge: null, reached: [], have: ['fix/pagination-offset'] }), NOW_MS)
  assert.ok(data.steps.at(-1)!.detail.includes('not in main yet'))
})

test('the story can be copied as plain text', () => {
  const { text } = buildWhere(facts(), NOW_MS)
  assert.ok(text.startsWith('Where did 8d3c5b2 go?'))
  assert.ok(text.includes('Branches that have it: main, feature/rate-limiter'))
  assert.ok(text.includes('Branches that do not: release/2.7'))
})

const pickPlan = (change: Partial<PickPlan> = {}): PickPlan => ({
  supported: true,
  hash: 'c20a6f8aaaa',
  subject: 'Pin transitive dependencies',
  message: 'Pin transitive dependencies\n\nFlagged by npm audit.\n',
  merge: false,
  target: 'release/2.7',
  targetTip: 'd7a4b65aaaa',
  current: false,
  alreadyHas: false,
  empty: false,
  files: [],
  conflicts: [],
  note: null,
  uncommitted: 6,
  error: null,
  ...change,
})

test('the message of a cherry-pick can record the original hash', () => {
  assert.equal(pickMessage('Fix it\n\nBody\n', 'abc123', true), 'Fix it\n\nBody\n\n(cherry picked from commit abc123)')
  assert.equal(pickMessage('Fix it\n\nBody\n', 'abc123', false), 'Fix it\n\nBody')
})

test('the cherry-pick dialog counts conflicts and explains what happens to uncommitted changes', () => {
  assert.equal(conflictHeading(1), '1 file would conflict')
  assert.equal(conflictHeading(3), '3 files would conflict')
  assert.equal(checkoutHint(6), 'You will need to commit or stash your 6 uncommitted changes first.')
  assert.equal(checkoutHint(1), 'You will need to commit or stash your 1 uncommitted change first.')
  assert.equal(checkoutHint(0), 'The branch is checked out when it is done.')
  assert.ok(stayHint(2).includes('not in the way'))
  assert.equal(pickConfirm(pickPlan()), 'Cherry-pick onto release/2.7')
  assert.equal(pickConfirm(pickPlan({ current: true })), 'Cherry-pick here')
  assert.equal(conflictExplain('release/2.7'), 'Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out release/2.7 and cherry-pick there.')
})

const movePlan = (change: Partial<MovePlan> = {}): MovePlan => ({
  branch: 'feature/oauth',
  current: false,
  from: 'e4c1f7aaaaa',
  to: 'a71d35eaaaa',
  subject: 'Merge pull request #418',
  kind: 'forward',
  adds: [],
  addCount: 4,
  leaves: [],
  leaveCount: 0,
  upstream: { name: 'origin/feature/oauth', hash: 'e4c1f7aaaaa' },
  uncommitted: 0,
  ...change,
})

test('moving a branch forward is a fast-forward and anything else is said plainly', () => {
  assert.equal(headline(movePlan()).tone, 'ok')
  assert.equal(headline(movePlan({ kind: 'back', leaveCount: 1 })).text, 'Moves the branch back')
  assert.equal(headline(movePlan({ kind: 'diverged', leaveCount: 2 })).note, '2 commits would no longer be on it')
  assert.equal(listHeading(movePlan()), '4 commits are added to the branch')
  assert.ok(listHeading(movePlan({ kind: 'back', leaveCount: 1 })).startsWith('1 commit would leave'))
  assert.equal(moveConfirm(movePlan()), 'Move branch')
  assert.equal(moveConfirm(movePlan({ kind: 'back' })), 'Move branch anyway')
})

test('the checked-out branch can only move forward, and a branch cannot move to where it is', () => {
  assert.equal(isBlocked(movePlan({ current: true })), false)
  assert.equal(isBlocked(movePlan({ current: true, kind: 'back' })), true)
  assert.equal(isBlocked(movePlan({ current: true, kind: 'diverged' })), true)
  assert.equal(isBlocked(movePlan({ kind: 'back' })), false)
  assert.equal(isBlocked(movePlan({ kind: 'same' })), true)
  assert.ok(checkoutRow(movePlan({ current: true, kind: 'back' })).includes('Reset'))
  assert.ok(checkoutRow(movePlan()).includes('working tree is not touched'))
})

test('the upstream stays where it was and the branch ends up ahead of it', () => {
  assert.equal(upstreamRow(movePlan()), 'origin/feature/oauth stays at e4c1f7a, the branch will be 4 ahead of it')
  assert.equal(upstreamRow(movePlan({ upstream: null })), null)
})

const context = { headName: 'main', headHash: 'h0', pendingCompare: null, localBranches: ['main', 'feature/x', 'release/2.7'] }
const flat = (items: MenuItem[]): MenuItem[] => items.flatMap((item) => [item, ...(item.children ?? [])])

test('the commit menu offers the tree actions and greys out branches that already have the commit', () => {
  const items = commitMenu('h1', 1, context, 'Ctrl+', { has: ['main'], tips: ['feature/x'], pinned: false })
  const where = items.find((item) => item.label === 'Where did this go?')!
  assert.deepEqual(where.command, { type: 'where', hash: 'h1' })
  const pick = items.find((item) => item.label === 'Cherry-pick onto branch')!
  assert.deepEqual(pick.children!.map((child) => [child.label, child.disabled === true]), [['main', true], ['feature/x', false], ['release/2.7', false]])
  assert.deepEqual(pick.children![1]!.command, { type: 'pick-onto', hash: 'h1', target: 'feature/x' })
  const move = items.find((item) => item.label === 'Move branch here')!
  assert.deepEqual(move.children!.map((child) => child.label), ['main', 'release/2.7'])
  assert.deepEqual(items.find((item) => item.label === 'Pin commit')!.command, { type: 'pin', hash: 'h1', pinned: true })
})

test('without facts every branch can be picked, and a pinned commit offers to unpin', () => {
  const items = commitMenu('h1', 1, context, 'Ctrl+', NO_FACTS)
  assert.ok(items.find((item) => item.label === 'Cherry-pick onto branch')!.children!.every((child) => !child.disabled))
  const pinned = commitMenu('h1', 1, context, 'Ctrl+', { ...NO_FACTS, pinned: true })
  assert.deepEqual(pinned.find((item) => item.label === 'Unpin commit')!.command, { type: 'pin', hash: 'h1', pinned: false })
  assert.equal(flat(commitMenu('h1', 1, { ...context, localBranches: [] }, 'Ctrl+')).find((item) => item.label === 'Cherry-pick onto branch')!.disabled, true)
})

test('the hover settings have defaults and stay inside their limits', () => {
  assert.equal(DEFAULT_SETTINGS.hoverCards, true)
  assert.equal(DEFAULT_SETTINGS.hoverDelay, 500)
  assert.equal(normalizeSettings({ hoverDelay: 'slow', hoverCards: 'yes' }).hoverDelay, 500)
  assert.equal(normalizeSettings({ hoverCards: false }).hoverCards, false)
  assert.deepEqual(sanitizeChange({ key: 'hoverDelay', value: 50 }), { key: 'hoverDelay', value: 100 })
  assert.deepEqual(sanitizeChange({ key: 'hoverDelay', value: 9000 }), { key: 'hoverDelay', value: 2000 })
})

import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { RebaseCheck, RebaseProgress } from '../src/core/model/rebase.ts'
import { ACTION_LIST, actionForKey, actionInfo } from '../src/core/rebase/actions.ts'
import { planSteps, summarize } from '../src/core/rebase/groups.ts'
import { newPlan, setAction, setMessage } from '../src/core/rebase/plan.ts'
import { helpText, segments, stepText } from '../src/core/rebase/progress-text.ts'
import { buildRows } from '../src/core/rebase/rows.ts'
import { headline, stopText, summaryTags } from '../src/core/rebase/text.ts'
import { COMMITS, INDEX } from './rebase-helpers.ts'

const start = () => newPlan(COMMITS, false)
const check = (steps: RebaseCheck['steps']): RebaseCheck => ({ supported: true, steps, error: null })
const row = (rows: ReturnType<typeof buildRows>, hash: string) => rows.find((item) => item.hash === hash)!

test('buildRows: rows git does not replay are locked and say why', () => {
  const rows = buildRows(start(), INDEX, null, 'main')
  assert.equal(row(rows, 'm').kind, 'locked')
  assert.match(row(rows, 'm').note!, /the branch is rebuilt on main/)
  const upstream = buildRows(newPlan([{ ...COMMITS[0]!, kind: 'upstream' }], false), new Map([['d', { ...COMMITS[0]!, kind: 'upstream' as const }]]), null, 'main')
  assert.match(upstream[0]!.note!, /main already has this change/)
})

test('buildRows: a squash joins the lane to the commit below and says where it went', () => {
  const plan = setAction(start(), 'b', 'squash')
  const rows = buildRows(plan, INDEX, null, 'main')
  assert.equal(row(rows, 'b').joinDown, true)
  assert.equal(row(rows, 'a').joinUp, true)
  assert.equal(row(rows, 'b').note, 'Squashed into First')
  assert.equal(row(rows, 'a').note, 'Result of 2 commits')
  assert.equal(buildRows(setAction(start(), 'b', 'fixup'), INDEX, null, 'main').find((item) => item.hash === 'b')!.note, 'Melted into First')
})

test('buildRows: an edited message shows its new subject, and a conflict shows as a warning with its files', () => {
  const edited = setMessage(setAction(start(), 'a', 'reword'), 'a', 'Renamed\n\nBody')
  const conflicted = check([{ hash: 'a', state: 'conflict', files: ['x.ts', 'y.ts', 'z.ts'] }, { hash: 'b', state: 'ok', files: [] }])
  const rows = buildRows(edited, INDEX, conflicted, 'main')
  assert.equal(row(rows, 'a').subject, 'Renamed')
  assert.equal(row(rows, 'a').edited, true)
  assert.equal(row(rows, 'a').note, 'Would conflict in x.ts, y.ts and 1 more')
  assert.deepEqual([row(rows, 'a').status, row(rows, 'a').warn, row(rows, 'b').status, row(rows, 'c').status], ['warn', true, 'ok', 'none'])
})

test('stopText: names the first commit that would stop, or the last commit, and its files', () => {
  const steps = planSteps(start(), INDEX)
  assert.equal(stopText(null, steps, INDEX), null)
  assert.equal(stopText(check([{ hash: 'a', state: 'ok', files: [] }]), steps, INDEX), null)
  assert.equal(stopText(check([{ hash: 'b', state: 'conflict', files: ['f.ts'] }]), steps, INDEX), 'Would stop at Second: f.ts')
  assert.equal(stopText(check([{ hash: 'd', state: 'conflict', files: ['f.ts', 'g.ts', 'h.ts'] }]), steps, INDEX), 'Would stop at the last commit: f.ts, g.ts and 1 more')
})

test('headline and summaryTags: what the footer says about the plan', () => {
  const plan = setAction(setAction(start(), 'b', 'squash'), 'c', 'drop')
  const summary = summarize(plan, INDEX)
  assert.equal(headline(summarize(start(), INDEX)), '4 commits')
  assert.equal(headline(summary), '4 commits become 2')
  const steps = planSteps(plan, INDEX)
  const input = { summary, check: null, checking: false, steps, index: INDEX, pushed: 2, upstream: 'origin/x', edited: true }
  assert.deepEqual(summaryTags(input).map((tag) => tag.text), ['1 squashed', '1 dropped', '2 are already on origin'])
  assert.equal(summaryTags({ ...input, checking: true }).at(-2)!.text, 'Checking for conflicts')
  assert.equal(summaryTags({ ...input, check: check([]) }).some((tag) => tag.text === 'No conflicts expected'), true)
  assert.equal(summaryTags({ ...input, check: { supported: false, steps: [], error: null } }).some((tag) => /cannot check/.test(tag.text)), true)
  assert.equal(summaryTags({ ...input, check: { supported: true, steps: [], error: 'boom' } }).some((tag) => tag.text === 'boom'), true)
  assert.equal(summaryTags({ ...input, edited: false, pushed: 1 }).at(-1)!.text, '1 is already on origin')
  assert.equal(summaryTags({ ...input, edited: false }).some((tag) => tag.text === 'No change to the plan yet'), true)
})

test('actions: the keys P R E S F D pick the actions, in either case', () => {
  assert.deepEqual(ACTION_LIST.map((item) => item.key).join(''), 'PRESFD')
  assert.equal(actionForKey('s'), 'squash')
  assert.equal(actionForKey('D'), 'drop')
  assert.equal(actionForKey('x'), null)
  assert.equal(actionInfo('fixup').label, 'Fixup')
})

const progress = (extra: Partial<RebaseProgress> = {}): RebaseProgress => ({ step: 2, total: 4, branch: 'feature/x', onto: 'main', stoppedHash: 'abcdef1234', stoppedSubject: 'Add limiter', reason: 'conflict', autostash: false, ...extra })

test('stepText: the step, and where it stopped when git says', () => {
  assert.equal(stepText(progress()), 'Step 2 of 4. Stopped at abcdef1 Add limiter')
  assert.equal(stepText(progress({ stoppedHash: null, stoppedSubject: '' })), 'Step 2 of 4.')
})

test('helpText: each reason says what to do, and an autostash says its changes come back', () => {
  assert.equal(helpText(progress(), 1), '1 file has conflicts. Resolve it, stage it, then continue.')
  assert.equal(helpText(progress(), 3), '3 files have conflicts. Resolve them, stage them, then continue.')
  assert.equal(helpText(progress({ reason: 'edit', autostash: true }), 0), 'Amend the commit if you want to, then continue. Your stashed changes come back when the rebase ends.')
  assert.match(helpText(progress({ reason: 'failed' }), 0), /command of the plan failed/)
})

test('segments: done before the current step, the current one, then what is left', () => {
  assert.deepEqual(segments(progress()), ['done', 'current', 'todo', 'todo'])
  assert.deepEqual(segments(progress({ step: 1, total: 1 })), ['current'])
  assert.deepEqual(segments(progress({ step: 1, total: 0 })), ['current'])
})

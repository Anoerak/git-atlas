import assert from 'node:assert/strict'
import { test } from 'node:test'
import { autosquashOrder } from '../src/core/rebase/autosquash.ts'
import { groups, planSteps, replayOrder, summarize, validate } from '../src/core/rebase/groups.ts'
import { indexCommits, isEdited, moveRow, newPlan, setAction, setMessage } from '../src/core/rebase/plan.ts'
import { COMMITS, INDEX, commit } from './rebase-helpers.ts'

const plan = () => newPlan(COMMITS, false)

test('newPlan: every replayed commit is a pick, merges and upstream rows are kept but have no action', () => {
  const start = plan()
  assert.deepEqual(start.order, ['d', 'c', 'm', 'b', 'a'])
  assert.deepEqual(start.actions, { d: 'pick', c: 'pick', b: 'pick', a: 'pick' })
  assert.equal(start.actions.m, undefined)
})

test('replayOrder: oldest first and without the rows git does not replay', () => {
  assert.deepEqual(replayOrder(plan()), ['a', 'b', 'c', 'd'])
})

test('setAction: only replayed rows change, and an unchanged action hands back the same plan', () => {
  const start = plan()
  assert.equal(setAction(start, 'a', 'pick'), start)
  assert.equal(setAction(start, 'm', 'drop'), start)
  assert.equal(setAction(start, 'a', 'drop').actions.a, 'drop')
})

test('setMessage: an empty text takes the edit back', () => {
  const written = setMessage(plan(), 'b', '  New title  ')
  assert.equal(written.messages.b, 'New title')
  assert.deepEqual(setMessage(written, 'b', '   ').messages, {})
  assert.equal(setMessage(plan(), 'b', null).messages.b, undefined)
})

test('moveRow: moves above another row or to the bottom, and ignores a move that changes nothing', () => {
  const start = plan()
  assert.deepEqual(moveRow(start, 'a', 'c').order, ['d', 'a', 'c', 'm', 'b'])
  assert.deepEqual(moveRow(start, 'd', null).order, ['c', 'm', 'b', 'a', 'd'])
  assert.equal(moveRow(start, 'c', 'c'), start)
  assert.equal(moveRow(start, 'c', 'm'), start)
  assert.equal(moveRow(start, 'zzz', 'c'), start)
  assert.equal(moveRow(start, 'a', 'zzz'), start)
})

test('isEdited: compares with the plan the editor started with', () => {
  const start = plan()
  assert.equal(isEdited(start, newPlan(COMMITS, false)), false)
  assert.equal(isEdited(setAction(start, 'a', 'drop'), newPlan(COMMITS, false)), true)
})

test('groups: a squash melts into the commit below it, a drop leaves a group out', () => {
  const edited = setAction(setAction(setAction(plan(), 'b', 'squash'), 'c', 'fixup'), 'd', 'drop')
  assert.deepEqual(groups(edited, INDEX).map(({ head, members }) => ({ head, members })), [{ head: 'a', members: ['b', 'c'] }])
})

test('groups: a squash after a dropped commit melts into the last kept one', () => {
  const edited = setAction(setAction(plan(), 'b', 'drop'), 'c', 'squash')
  assert.deepEqual(groups(edited, INDEX).map(({ head, members }) => ({ head, members })), [{ head: 'a', members: ['c'] }, { head: 'd', members: [] }])
})

test('groups: a message counts for a group that melts, and for a reword only when it differs from the original', () => {
  const squashed = setMessage(setAction(plan(), 'b', 'squash'), 'a', 'Both together')
  assert.equal(groups(squashed, INDEX).find((group) => group.head === 'a')?.message, 'Both together')
  const same = setMessage(setAction(plan(), 'c', 'reword'), 'c', 'Third\n\nThird body')
  assert.equal(groups(same, INDEX).find((group) => group.head === 'c')?.message, null)
  const changed = setMessage(setAction(plan(), 'c', 'reword'), 'c', 'Third, better')
  assert.equal(groups(changed, INDEX).find((group) => group.head === 'c')?.message, 'Third, better')
})

test('planSteps: oldest first, with the group message on the head only', () => {
  const edited = setMessage(setAction(plan(), 'b', 'squash'), 'a', 'Both together')
  assert.deepEqual(planSteps(edited, INDEX).slice(0, 2), [
    { hash: 'a', action: 'pick', message: 'Both together' },
    { hash: 'b', action: 'squash', message: null },
  ])
})

test('validate: refuses an empty plan, a plan that drops everything and a first commit that melts into nothing', () => {
  assert.equal(validate(plan(), INDEX), null)
  const nothing = newPlan([commit('m', 'Merge main', 'merge')], false)
  assert.match(validate(nothing, indexCommits([commit('m', 'Merge main', 'merge')]))!, /nothing to rebase/)
  const dropped = ['a', 'b', 'c', 'd'].reduce((next, hash) => setAction(next, hash, 'drop'), plan())
  assert.match(validate(dropped, INDEX)!, /Every commit is dropped/)
  assert.match(validate(setAction(plan(), 'a', 'squash'), INDEX)!, /First has no commit below it/)
  assert.match(validate(setAction(setAction(plan(), 'a', 'drop'), 'b', 'fixup'), INDEX)!, /Second has no commit below it/)
})

test('summarize: counts what the plan does', () => {
  const edited = setAction(setAction(setAction(setAction(plan(), 'b', 'squash'), 'c', 'drop'), 'd', 'edit'), 'a', 'reword')
  const withMessage = setMessage(edited, 'a', 'Renamed first')
  assert.deepEqual(summarize(withMessage, INDEX), { total: 4, result: 2, squashed: 1, reworded: 0, dropped: 1, edits: 1 })
  assert.equal(summarize(setMessage(setAction(plan(), 'd', 'reword'), 'd', 'Fourth, better'), INDEX).reworded, 1)
})

test('autosquash: a fixup! and a squash! commit go right after the commit they name', () => {
  const commits = [commit('4', 'squash! Add limiter'), commit('3', 'Other work'), commit('2', 'fixup! Add limiter'), commit('1', 'Add limiter')]
  const index = indexCommits(commits)
  const result = newPlan(commits, true)
  assert.deepEqual(replayOrder(result), ['1', '2', '4', '3'])
  assert.deepEqual([result.actions['1'], result.actions['2'], result.actions['4'], result.actions['3']], ['pick', 'fixup', 'squash', 'pick'])
  assert.deepEqual(groups(result, index).map(({ head, members }) => ({ head, members })), [{ head: '1', members: ['2', '4'] }, { head: '3', members: [] }])
})

test('autosquash: a marker without a target, and a target found by hash, are handled', () => {
  const lonely = [commit('2', 'fixup! Nothing like it'), commit('1', 'Something')]
  assert.deepEqual(autosquashOrder(newPlan(lonely, false), indexCommits(lonely)), newPlan(lonely, false))
  const byHash = [commit('2', 'fixup! abc1234'), commit('abc1234ffff', 'Real commit')]
  assert.deepEqual(replayOrder(newPlan(byHash, true)), ['abc1234ffff', '2'])
})

test('autosquash: the rows git does not replay keep their places', () => {
  const commits = [commit('3', 'fixup! One'), commit('m', 'Merge', 'merge'), commit('2', 'Two'), commit('1', 'One')]
  assert.deepEqual(newPlan(commits, true).order, ['2', 'm', '3', '1'])
})

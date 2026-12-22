import assert from 'node:assert/strict'
import { test } from 'node:test'
import { entryText } from '../src/core/reflog/describe.ts'
import { readEntries } from '../src/core/reflog/annotate.ts'
import { checkoutMove, classify, parseReflog, rebaseStep } from '../src/core/reflog/parse.ts'
import { planUndo } from '../src/core/reflog/undo-plan.ts'

const FULL = '5e71165c5cabf4f4a5acd6110ac1c08c800682ba'

// Real subjects from git 2.54, newest first, as `git reflog` wrote them for one session.
const SESSION: [string, string][] = [
  ['0f5fd9c', `checkout: moving from ${FULL} to main`],
  ['5e71165', 'checkout: moving from feature to HEAD~1'],
  ['4b86d6e', 'commit: Redo'],
  ['5e71165', 'reset: moving to HEAD~1'],
  ['0f5fd9c', 'rebase (finish): returning to refs/heads/feature'],
  ['0f5fd9c', 'rebase (start): checkout main'],
  ['5144d50', 'checkout: moving from main to feature'],
  ['0f5fd9c', "merge feature: Merge made by the 'ort' strategy."],
  ['5e71165', 'commit: Fourth on main'],
  ['1e23797', 'checkout: moving from feature to main'],
  ['5144d50', 'commit (amend): Third amended'],
  ['f229199', 'commit: Third on feature'],
  ['1e23797', 'checkout: moving from main to feature'],
  ['1e23797', 'commit: Second'],
  ['e7948c2', 'commit (initial): First'],
]

const text = (rows: [string, string][]) => rows.map(([hash, subject], index) => `${hash}\x1fHEAD@{${1797364500 - index}}\x1f${subject}`).join('\n')
const entries = (rows: [string, string][], branch: string | null) => readEntries(text(rows), branch)

test('parseReflog: reads the hash, the time and the subject of every line', () => {
  const raw = parseReflog(text(SESSION))
  assert.equal(raw.length, 15)
  assert.deepEqual(raw[2], { hash: '4b86d6e', time: 1797364498, subject: 'commit: Redo' })
  assert.equal(parseReflog('').length, 0)
})

test('classify: every kind of entry git writes', () => {
  const kinds = SESSION.map(([, subject]) => classify(subject))
  assert.deepEqual(kinds, ['checkout', 'checkout', 'commit', 'reset', 'rebase', 'rebase', 'checkout', 'merge', 'commit', 'checkout', 'amend', 'commit', 'checkout', 'commit', 'commit'])
  assert.equal(classify('commit (merge): Merge branch x'), 'merge')
  assert.equal(classify('pull: Fast-forward'), 'pull')
  assert.equal(classify('pull --rebase (finish): returning to refs/heads/main'), 'rebase')
  assert.equal(classify('cherry-pick: Add a thing'), 'cherry-pick')
  assert.equal(classify('revert: Revert "x"'), 'revert')
  assert.equal(classify('clone: from https://example.com/a.git'), 'other')
})

test('rebaseStep and checkoutMove read the parts of a subject', () => {
  assert.equal(rebaseStep('rebase (pick): Add x'), 'pick')
  assert.equal(rebaseStep('rebase (finish): returning to refs/heads/a'), 'finish')
  assert.equal(rebaseStep('pull: Fast-forward'), null)
  assert.deepEqual(checkoutMove('checkout: moving from main to feature/x'), { from: 'main', to: 'feature/x' })
  assert.equal(checkoutMove('commit: moving from a to b'), null)
})

test('annotate: each entry knows the branch it moved, across switches and a rebase', () => {
  const branches = entries(SESSION, 'main').map((entry) => entry.branch)
  assert.deepEqual(branches, ['main', null, 'feature', 'feature', 'feature', null, 'feature', 'main', 'main', 'main', 'feature', 'feature', 'feature', 'main', 'main'])
})

test('annotate: only entries of the checked-out branch that are not the tip can be restored', () => {
  const restorable = entries(SESSION, 'main').flatMap((entry, index) => (entry.restorable ? [index] : []))
  assert.deepEqual(restorable, [8, 9, 13, 14])
  assert.equal(entries(SESSION, null).some((entry) => entry.restorable), false)
})

test('planUndo: a commit goes back soft, so its changes stay staged', () => {
  const { plan } = planUndo(entries(SESSION.slice(2, 4), 'feature'))
  assert.equal(plan?.mode, 'soft')
  assert.equal(plan?.title, 'Undo commit')
  assert.equal(plan?.hash, '5e71165')
  assert.match(plan?.detail ?? '', /"Redo" is removed/)
})

test('planUndo: an amend goes back soft to the commit before it', () => {
  const { plan } = planUndo(entries(SESSION.slice(10), 'feature'))
  assert.equal(plan?.title, 'Undo amend')
  assert.equal(plan?.mode, 'soft')
  assert.equal(plan?.hash, 'f229199')
})

test('planUndo: a merge goes back keeping uncommitted changes', () => {
  const { plan } = planUndo(entries(SESSION.slice(7), 'main'))
  assert.equal(plan?.mode, 'keep')
  assert.equal(plan?.title, 'Undo merge')
  assert.equal(plan?.hash, '5e71165')
})

test('planUndo: a checkout switches back to the branch it came from', () => {
  const { plan } = planUndo(entries(SESSION.slice(9), 'main'))
  assert.deepEqual({ mode: plan?.mode, ref: plan?.ref, hash: plan?.hash }, { mode: 'checkout', ref: 'feature', hash: '5144d50' })
  const detached = planUndo(entries(SESSION.slice(0, 3), 'main')).plan
  assert.equal(detached?.ref, null)
  assert.match(detached?.detail ?? '', /5e71165/)
})

test('planUndo: a finished rebase goes back to the tip before it started', () => {
  const { plan } = planUndo(entries(SESSION.slice(4), 'feature'))
  assert.equal(plan?.title, 'Undo rebase')
  assert.equal(plan?.mode, 'keep')
  assert.equal(plan?.hash, '5144d50')
})

test('planUndo: says why there is nothing to undo', () => {
  assert.match(planUndo([]).reason ?? '', /no history/)
  assert.match(planUndo(entries(SESSION.slice(14), 'main')).reason ?? '', /first entry/)
  const midRebase: [string, string][] = [['aaaaaaa', 'rebase (pick): Add x'], ['bbbbbbb', 'rebase (start): checkout main'], ['ccccccc', 'commit: x']]
  assert.match(planUndo(entries(midRebase, null)).reason ?? '', /rebase is in progress/)
  assert.match(planUndo(entries([['aaaaaaa', 'rebase (finish): returning to refs/heads/a'], ['bbbbbbb', 'commit: x']], 'a')).reason ?? '', /no longer in the reflog/)
  assert.match(planUndo(entries([['aaaaaaa', 'clone: from x'], ['bbbbbbb', 'commit: x']], 'a')).reason ?? '', /cannot undo/)
  assert.match(planUndo(entries([['aaaaaaa', 'reset: moving to HEAD'], ['aaaaaaa', 'commit: x']], 'a')).reason ?? '', /did not move/)
})

test('entryText: drops the words the kind label already says', () => {
  assert.equal(entryText('commit', 'commit: Fix it'), 'Fix it')
  assert.equal(entryText('amend', 'commit (amend): Fix it'), 'Fix it')
  assert.equal(entryText('checkout', `checkout: moving from ${FULL} to main`), '5e71165 → main')
  assert.equal(entryText('rebase', 'rebase (pick): Add x'), 'pick: Add x')
  assert.equal(entryText('merge', "merge feature: Merge made by the 'ort' strategy."), "feature: Merge made by the 'ort' strategy.")
  assert.equal(entryText('pull', 'pull: Fast-forward'), 'Fast-forward')
  assert.equal(entryText('other', 'clone: from x'), 'from x')
})

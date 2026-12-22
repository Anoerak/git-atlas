import assert from 'node:assert/strict'
import { test } from 'node:test'
import { composeMessage, splitMessage } from '../src/core/rebase/message.ts'
import { planSteps } from '../src/core/rebase/groups.ts'
import { newPlan, setAction, setMessage } from '../src/core/rebase/plan.ts'
import { shellQuote, buildTodo } from '../src/core/rebase/todo.ts'
import { COMMITS, INDEX } from './rebase-helpers.ts'

const OPTIONS = { dir: '/repo/.git/git-atlas-rebase', git: '/usr/bin/git' }
const todo = (edit: (plan: ReturnType<typeof newPlan>) => ReturnType<typeof newPlan>) => buildTodo(planSteps(edit(newPlan(COMMITS, false)), INDEX), OPTIONS)

test('buildTodo: an unedited plan is a list of picks, oldest first', () => {
  assert.equal(todo((plan) => plan).text, 'pick a\npick b\npick c\npick d\n')
})

test('buildTodo: drop, edit, squash and fixup are written as git reads them', () => {
  const result = todo((plan) => setAction(setAction(setAction(setAction(plan, 'a', 'edit'), 'b', 'squash'), 'c', 'fixup'), 'd', 'drop'))
  assert.equal(result.text, 'edit a\nsquash b\nfixup c\ndrop d\n')
  assert.deepEqual(result.files, [])
})

test('buildTodo: a reworded commit is amended with its message right after it, so no editor opens', () => {
  const result = todo((plan) => setMessage(setAction(plan, 'b', 'reword'), 'b', 'Second, better\n\nWith a body'))
  assert.equal(result.text, "pick a\npick b\nexec '/usr/bin/git' commit --amend --allow-empty -F '/repo/.git/git-atlas-rebase/message-1.txt'\npick c\npick d\n")
  assert.deepEqual(result.files, [{ name: 'message-1.txt', text: 'Second, better\n\nWith a body\n' }])
})

test('buildTodo: a squash with a message melts its members with fixup and lets the amend decide the text', () => {
  const result = todo((plan) => setMessage(setAction(setAction(plan, 'b', 'squash'), 'c', 'squash'), 'a', 'All three'))
  assert.equal(result.text, "pick a\nfixup b\nfixup c\nexec '/usr/bin/git' commit --amend --allow-empty -F '/repo/.git/git-atlas-rebase/message-1.txt'\npick d\n")
})

test('buildTodo: a squash without a message stays a squash, so git combines the messages itself', () => {
  assert.equal(todo((plan) => setAction(plan, 'b', 'squash')).text, 'pick a\nsquash b\npick c\npick d\n')
})

test('buildTodo: two edited groups get one file each, in order', () => {
  const result = todo((plan) => setMessage(setMessage(setAction(setAction(plan, 'a', 'reword'), 'c', 'reword'), 'a', 'One'), 'c', 'Three'))
  assert.deepEqual(result.files.map((file) => file.name), ['message-1.txt', 'message-2.txt'])
  assert.equal(result.text.match(/exec/g)?.length, 2)
})

test('shellQuote: single quotes, with an apostrophe escaped, and slashes for Windows paths', () => {
  assert.equal(shellQuote('/a b/c'), "'/a b/c'")
  assert.equal(shellQuote("/it's/here"), "'/it'\\''s/here'")
  assert.equal(shellQuote('C:\\repo\\.git'), "'C:/repo/.git'")
})

test('splitMessage and composeMessage: subject and description round trip, and an empty subject takes the fallback', () => {
  assert.deepEqual(splitMessage('Title\n\nBody line\nSecond line\n'), { subject: 'Title', description: 'Body line\nSecond line' })
  assert.deepEqual(splitMessage(''), { subject: '', description: '' })
  assert.equal(composeMessage({ subject: 'Title', description: 'Body' }, 'Old'), 'Title\n\nBody')
  assert.equal(composeMessage({ subject: '  ', description: '' }, 'Old'), 'Old')
  assert.equal(composeMessage({ subject: '', description: 'Only a body' }, 'Old'), 'Old\n\nOnly a body')
})

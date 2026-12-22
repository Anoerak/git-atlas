import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cleanOutput, gitMessage, stderrOf } from '../src/host/git/git-message.ts'

// Real `git pull` output (git 2.54), kept as git prints it.
const DIVERGED = `From /tmp/remote
   1697c60..6739c8d  main       -> origin/main
hint: You have divergent branches and need to specify how to reconcile them.
hint: You can do so by running one of the following commands sometime before
hint: your next pull:
hint:
hint:   git config pull.rebase false  # merge
fatal: Need to specify how to reconcile divergent branches.
`

const NO_TRACKING = `There is no tracking information for the current branch.
Please specify which branch you want to merge with.
See git-pull(1) for details.

    git pull <remote> <branch>
`

test('gitMessage: picks the fatal line, not the fetch output or the hints before it', () => {
  assert.equal(gitMessage(DIVERGED), 'fatal: Need to specify how to reconcile divergent branches.')
})

test('gitMessage: with no fatal or error line it takes the first line that is not noise', () => {
  assert.equal(gitMessage(NO_TRACKING), 'There is no tracking information for the current branch.')
  assert.equal(gitMessage('hint: something\nFrom /tmp/x\nthe actual problem\n'), 'the actual problem')
})

test('gitMessage: keeps the files that follow a line ending in a colon', () => {
  const text = 'error: Your local changes to the following files would be overwritten by merge:\n\ta.ts\n\tb.ts\nPlease commit your changes or stash them before you merge.\nAborting\n'
  assert.equal(gitMessage(text), 'error: Your local changes to the following files would be overwritten by merge: a.ts b.ts')
})

test('gitMessage: nothing in, nothing out', () => {
  assert.equal(gitMessage(''), '')
  assert.equal(gitMessage('\n\n'), '')
})

test('stderrOf: reads the reason the built-in git extension keeps next to its generic message', () => {
  assert.equal(stderrOf(Object.assign(new Error('Failed to execute git'), { stderr: 'fatal: x' })), 'fatal: x')
  assert.equal(stderrOf(new Error('plain')), '')
  assert.equal(stderrOf(null), '')
  assert.equal(stderrOf({ stderr: 42 }), '')
})

const ESC = String.fromCharCode(27)
const colour = (code: string, text: string) => `${ESC}[${code}m${text}${ESC}[0m`

// A pre-commit hook that frames its report in a box and colours it: git adds nothing of its own.
const HOOK_REPORT = [
  colour('0;36', '╔════════════════════════════════╗'),
  colour('0;36', '║       PRE-COMMIT CHECKS        ║'),
  colour('0;36', '╚════════════════════════════════╝'),
  'Checking 3 staged files...',
  `${colour('1;31', 'src/a.ts')}: 2 problems`,
  "  line 4: unused variable 'x'",
  'Commit blocked: fix the problems above',
].join('\n')

test('cleanOutput: removes colours and cursor codes, keeps only the last redraw of a line', () => {
  assert.equal(cleanOutput(colour('1;32', 'ok') + ' done'), 'ok done')
  assert.equal(cleanOutput(`${ESC}]0;title\u0007text${ESC}[2K${ESC}[1Gmore`), 'textmore')
  assert.equal(cleanOutput('Receiving 10%\rReceiving 60%\rReceiving 100%\ndone\r\nnext'), 'Receiving 100%\ndone\nnext')
})

test('gitMessage: a hook report that starts with a box border gives the lines that say why, not the border', () => {
  const message = gitMessage(HOOK_REPORT)
  assert.ok(!message.includes(ESC) && !message.includes('╔'))
  assert.equal(message.split('\n').at(-1), 'Commit blocked: fix the problems above')
  assert.ok(message.includes('src/a.ts: 2 problems'))
})

test('gitMessage: a long report without an error line shows its last lines; a short one keeps its first', () => {
  const long = Array.from({ length: 30 }, (_, index) => `step ${index + 1} ok`).join('\n') + '\nstep 31 failed'
  const lines = gitMessage(long).split('\n')
  assert.deepEqual([lines.length, lines.at(-1)], [6, 'step 31 failed'])
  assert.equal(gitMessage('one line\nsecond line\n'), 'one line')
})

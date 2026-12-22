import assert from 'node:assert/strict'
import { chmodSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { act, createFixture, ok, stoppedOnConflicts } from './harness.ts'
import type { Fixture } from './harness.ts'
import { outputLog, recorded } from './vscode-stub.ts'

const staged = (fx: Fixture) => fx.git('diff', '--cached', '--name-only').split('\n').filter(Boolean).sort()

test('stage, unstage and first commit work before any commit exists, with awkward file names', async () => {
  const fx = createFixture(false)
  const names = ['plain.txt', 'with space.txt', '-dash.txt', 'sub/dir/file.txt']
  for (const name of names) fx.write(name, 'x\n')
  ok(await act(fx, { kind: 'stage', paths: names }))
  assert.deepEqual(staged(fx), [...names].sort())
  ok(await act(fx, { kind: 'unstage', paths: ['with space.txt', '-dash.txt'] }))
  assert.deepEqual(staged(fx), ['plain.txt', 'sub/dir/file.txt'])
  ok(await act(fx, { kind: 'unstageAll' }))
  assert.deepEqual(staged(fx), [])
  ok(await act(fx, { kind: 'stage', paths: names }))
  assert.equal((await act(fx, { kind: 'commit', message: '  ', amend: false })).message, 'Enter a commit message.')
  const message = 'First commit\n\nBody with "quotes", $HOME and `ticks`'
  ok(await act(fx, { kind: 'commit', message, amend: false }))
  assert.equal(fx.git('log', '-1', '--format=%B').trim(), message)
})

test('commit: nothing staged is refused; amend keeps or replaces the message', async () => {
  const fx = createFixture()
  assert.equal((await act(fx, { kind: 'commit', message: 'x', amend: false })).message, 'Nothing is staged. Stage some changes first.')
  fx.write('a.txt', 'a\n')
  fx.git('add', '--', 'a.txt')
  ok(await act(fx, { kind: 'commit', message: 'Add a', amend: false }))
  const total = fx.git('rev-list', '--count', 'HEAD').trim()
  fx.write('b.txt', 'b\n')
  fx.git('add', '--', 'b.txt')
  ok(await act(fx, { kind: 'commit', message: '', amend: true }))
  assert.deepEqual([fx.git('log', '-1', '--format=%s').trim(), fx.git('rev-list', '--count', 'HEAD').trim()], ['Add a', total])
  assert.equal(fx.git('show', '--name-only', '--format=', 'HEAD').trim().split('\n').sort().join(), 'a.txt,b.txt')
  ok(await act(fx, { kind: 'commit', message: 'Add a and b', amend: true }))
  assert.deepEqual([fx.git('log', '-1', '--format=%s').trim(), fx.git('rev-list', '--count', 'HEAD').trim()], ['Add a and b', total])
})

test('discard: tracked, deleted and untracked files, only after a confirmation', async () => {
  const fx = createFixture()
  fx.commit('t.txt', 'orig\n', 'Add t')
  fx.commit('gone.txt', 'keep\n', 'Add gone')
  fx.write('t.txt', 'changed\n')
  rmSync(join(fx.dir, 'gone.txt'))
  fx.write('u.txt', 'new\n')
  fx.write('dir/inner file.txt', 'n\n')
  const files = [
    { path: 't.txt', untracked: false },
    { path: 'gone.txt', untracked: false },
    { path: 'u.txt', untracked: true },
    { path: 'dir/inner file.txt', untracked: true },
  ]
  ok(await act(fx, { kind: 'discard', files }, { confirm: [false] }))
  assert.equal(fx.git('status', '--porcelain').trim().split('\n').length, 4)
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.deepEqual([readFileSync(join(fx.dir, 't.txt'), 'utf8'), readFileSync(join(fx.dir, 'gone.txt'), 'utf8'), fx.git('status', '--porcelain').trim()], ['orig\n', 'keep\n', ''])
})

test('discard: a file staged and edited again goes back to its staged content', async () => {
  const fx = createFixture()
  fx.write('v.txt', 'v1\n')
  fx.git('add', '--', 'v.txt')
  fx.write('v.txt', 'v2\n')
  ok(await act(fx, { kind: 'discard', files: [{ path: 'v.txt', untracked: false }] }, { confirm: [true] }))
  assert.deepEqual([fx.git('show', ':v.txt'), staged(fx)], ['v1\n', ['v.txt']])
})

test('stash: save with untracked files, apply keeps it, pop removes it, drop and cancel are safe', async () => {
  const fx = createFixture()
  fx.commit('s.txt', 's\n', 'Add s')
  fx.write('s.txt', 'dirty\n')
  fx.write('untracked.txt', 'u\n')
  ok(await act(fx, { kind: 'stash' }, { texts: ['my stash'] }))
  assert.deepEqual([fx.git('status', '--porcelain').trim(), /my stash/.test(fx.git('stash', 'list'))], ['', true])
  const empty = await act(fx, { kind: 'stash' }, { texts: [''] })
  assert.deepEqual([empty.ok, empty.message], [false, 'There are no changes to stash.'])
  ok(await act(fx, { kind: 'stashApply', ref: 'stash@{0}' }))
  assert.deepEqual([fx.git('status', '--porcelain').trim().split('\n').length, fx.git('stash', 'list').trim() !== ''], [2, true])
  fx.git('reset', '-q', '--hard')
  fx.git('clean', '-fdq')
  ok(await act(fx, { kind: 'stashPop', ref: 'stash@{0}' }))
  assert.deepEqual([fx.git('stash', 'list').trim(), fx.git('status', '--porcelain').trim().split('\n').length], ['', 2])
  ok(await act(fx, { kind: 'stash' }, { texts: [undefined] }))
  assert.equal(fx.git('stash', 'list').trim(), '')
  ok(await act(fx, { kind: 'stash' }, { texts: ['again'] }))
  ok(await act(fx, { kind: 'stashDrop', ref: 'stash@{0}' }, { confirm: [false] }))
  assert.notEqual(fx.git('stash', 'list').trim(), '')
  ok(await act(fx, { kind: 'stashDrop', ref: 'stash@{0}' }, { confirm: [true] }))
  assert.equal(fx.git('stash', 'list').trim(), '')
})

test('stash: applying onto a conflicting change stops with a clear message', async () => {
  const fx = createFixture()
  fx.commit('c.txt', 'base\n', 'Add c')
  fx.write('c.txt', 'stashed\n')
  ok(await act(fx, { kind: 'stash' }, { texts: ['clash'] }))
  fx.commit('c.txt', 'committed\n', 'Change c')
  stoppedOnConflicts(await act(fx, { kind: 'stashApply', ref: 'stash@{0}' }))
})

test('copy, open a file and open a commit on its remote', async () => {
  const fx = createFixture()
  const hash = fx.git('rev-parse', 'HEAD').trim()
  ok(await act(fx, { kind: 'copy', text: 'abc' }))
  ok(await act(fx, { kind: 'copyMessage', hash }))
  assert.deepEqual(recorded.clipboard.slice(-2), ['abc', 'Initial commit'])
  ok(await act(fx, { kind: 'openFile', path: 'README.md' }))
  assert.equal(recorded.documents.at(-1), join(fx.dir, 'README.md'))
  fx.git('remote', 'set-url', 'origin', 'git@github.com:acme/harbor-api.git')
  ok(await act(fx, { kind: 'openUrl', hash }))
  assert.equal(recorded.opened.at(-1), `https://github.com/acme/harbor-api/commit/${hash}`)
  fx.git('remote', 'set-url', 'origin', '/local/path')
  assert.equal((await act(fx, { kind: 'openUrl', hash })).ok, false)
})

const HOOK = (exit: number) => `#!/bin/sh
printf '\\033[0;36m╔════════════════╗\\033[0m\\n'
printf '\\033[0;36m║ PRE-COMMIT     ║\\033[0m\\n'
printf '\\033[0;36m╚════════════════╝\\033[0m\\n'
echo "Checking 1 staged file..."
echo "src/a.ts: 2 problems"
echo "Commit blocked: fix the problems above"
exit ${exit}
`

function installHook(fx: Fixture, exit: number): void {
  const path = join(fx.dir, '.git', 'hooks', 'pre-commit')
  writeFileSync(path, HOOK(exit))
  chmodSync(path, 0o755)
}

test('commit: a failing pre-commit hook gives its own report, clean, and keeps the full text in the output', async () => {
  const fx = createFixture()
  installHook(fx, 1)
  fx.write('a.txt', 'a\n')
  fx.git('add', '--', 'a.txt')
  const before = fx.git('rev-list', '--count', 'HEAD')
  const result = await act(fx, { kind: 'commit', message: 'Add a', amend: false })
  assert.equal(result.ok, false)
  assert.ok(!result.message?.includes('\u001b') && !result.message?.includes('╔'))
  assert.equal(result.message?.split('\n').at(-1), 'Commit blocked: fix the problems above')
  assert.equal(result.output, true)
  assert.ok(outputLog.some((line) => line.includes('Checking 1 staged file...') && line.includes('PRE-COMMIT')))
  assert.equal(fx.git('rev-list', '--count', 'HEAD'), before)
})

test('commit: a passing hook that prints colours does not get in the way', async () => {
  const fx = createFixture()
  installHook(fx, 0)
  fx.write('b.txt', 'b\n')
  fx.git('add', '--', 'b.txt')
  ok(await act(fx, { kind: 'commit', message: 'Add b', amend: false }))
  assert.equal(fx.git('log', '-1', '--format=%s').trim(), 'Add b')
})

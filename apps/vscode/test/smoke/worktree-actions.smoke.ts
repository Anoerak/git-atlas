import assert from 'node:assert/strict'
import { chmodSync, existsSync, lstatSync, mkdirSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import type { DiscardTarget } from '../../src/core/protocol/actions.ts'
import { discardTarget } from '../../src/core/protocol/discard-target.ts'
import { readParsedStatus } from '../../src/host/git/read-status.ts'
import { act, createFixture, ok, stoppedOnConflicts } from './harness.ts'
import type { Fixture } from './harness.ts'
import { outputLog, recorded } from './vscode-stub.ts'

const staged = (fx: Fixture) => fx.git('diff', '--cached', '--name-only').split('\n').filter(Boolean).sort()
const target = (path: string, untracked = false): DiscardTarget => ({ path, untracked, added: false, oldPath: null })
const porcelain = (fx: Fixture) => fx.git('status', '--porcelain', '--untracked-files=all')
const read = (fx: Fixture, path: string) => readFileSync(join(fx.dir, path), 'utf8')
const exists = (fx: Fixture, path: string) => existsSync(join(fx.dir, path))

// The targets as the Changes list makes them, from git's own status.
const changes = async (fx: Fixture) => (await readParsedStatus(fx.repo.git)).changed.map((file) => discardTarget(file, false))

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
  const files = [target('t.txt'), target('gone.txt'), target('u.txt', true), target('dir/inner file.txt', true)]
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
  ok(await act(fx, { kind: 'discard', files: [target('v.txt')] }, { confirm: [true] }))
  assert.deepEqual([fx.git('show', ':v.txt'), staged(fx)], ['v1\n', ['v.txt']])
})

test('discard: a file added with intent-to-add is deleted, not left empty, and the question says so', async () => {
  const fx = createFixture()
  fx.write('new/deep/n.txt', 'new\n')
  fx.git('add', '-N', '--', 'new/deep/n.txt')
  fx.write('README.md', 'edited\n')
  const files = (await changes(fx)).filter((file) => file.path !== 'README.md')
  ok(await act(fx, { kind: 'discard', files }, { confirm: [false] }))
  assert.equal(recorded.warnings.at(-1)?.detail, 'New files are deleted. This cannot be undone.')
  assert.equal(read(fx, 'new/deep/n.txt'), 'new\n')
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.equal(exists(fx, 'new/deep/n.txt'), false)
  assert.equal(porcelain(fx), ' M README.md\n')
})

test('discard: a file renamed with intent-to-add gets its old name back', async () => {
  const fx = createFixture()
  renameSync(join(fx.dir, 'README.md'), join(fx.dir, 'NOTES.md'))
  fx.git('add', '-N', '--', 'NOTES.md')
  const files = await changes(fx)
  assert.deepEqual(files.map((file) => [file.path, file.oldPath]), [['NOTES.md', 'README.md']])
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.deepEqual([exists(fx, 'NOTES.md'), read(fx, 'README.md'), porcelain(fx)], [false, '# Harbor\n', ''])
})

test('discard: a copy made with intent-to-add is deleted and its source keeps its changes', async () => {
  const fx = createFixture()
  fx.commit('a.txt', 'one\ntwo\nthree\n', 'Add a')
  fx.git('config', 'status.renames', 'copies')
  fx.write('c.txt', 'one\ntwo\nthree\n')
  fx.write('a.txt', 'one\ntwo\nthree\nfour\n')
  fx.git('add', '-N', '--', 'c.txt')
  const files = (await changes(fx)).filter((file) => file.path === 'c.txt')
  assert.deepEqual(files.map((file) => [file.added, file.oldPath]), [[true, null]])
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.deepEqual([exists(fx, 'c.txt'), porcelain(fx)], [false, ' M a.txt\n'])
})

test('discard: an edit after a staged rename leaves the rename alone', async () => {
  const fx = createFixture()
  fx.git('mv', 'README.md', 'NOTES.md')
  fx.write('NOTES.md', '# Harbor\nand more\n')
  ok(await act(fx, { kind: 'discard', files: await changes(fx) }, { confirm: [true] }))
  assert.deepEqual([read(fx, 'NOTES.md'), exists(fx, 'README.md'), porcelain(fx)], ['# Harbor\n', false, 'R  README.md -> NOTES.md\n'])
})

test('discard: a folder standing at the old name of a rename is not deleted, and nothing else is discarded', async () => {
  const fx = createFixture()
  fx.commit('a.txt', 'a\n', 'Add a')
  renameSync(join(fx.dir, 'README.md'), join(fx.dir, 'NOTES.md'))
  fx.write('README.md/mine.txt', 'mine\n')
  fx.git('add', '-N', '--', 'NOTES.md')
  fx.write('a.txt', 'edited\n')
  const files = await changes(fx)
  const result = await act(fx, { kind: 'discard', files }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: restoring README.md would delete the folder now at README.md. Move it first.'])
  assert.deepEqual([read(fx, 'README.md/mine.txt'), read(fx, 'NOTES.md'), read(fx, 'a.txt')], ['mine\n', '# Harbor\n', 'edited\n'])
  renameSync(join(fx.dir, 'README.md'), join(fx.dir, 'moved away'))
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.deepEqual([read(fx, 'README.md'), exists(fx, 'NOTES.md'), read(fx, 'a.txt')], ['# Harbor\n', false, 'a\n'])
})

test('discard: a file standing where a folder of the old name was is not deleted', async () => {
  const fx = createFixture()
  fx.commit('dir/sub/in.txt', 'in\n', 'Add in')
  renameSync(join(fx.dir, 'dir/sub/in.txt'), join(fx.dir, 'moved.txt'))
  rmSync(join(fx.dir, 'dir/sub'), { recursive: true })
  fx.write('dir/sub', 'mine\n')
  fx.git('add', '-N', '--', 'moved.txt')
  const files = await changes(fx)
  assert.deepEqual(files.map((file) => file.oldPath), ['dir/sub/in.txt'])
  const result = await act(fx, { kind: 'discard', files }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: restoring dir/sub/in.txt would delete the file now at dir/sub. Move it first.'])
  assert.deepEqual([read(fx, 'dir/sub'), read(fx, 'moved.txt')], ['mine\n', 'in\n'])
})

test('discard: a folder standing at the name of a deleted file is not deleted, and nothing else is discarded', async () => {
  const fx = createFixture()
  fx.commit('a.txt', 'a\n', 'Add a')
  rmSync(join(fx.dir, 'a.txt'))
  fx.write('a.txt/mine.txt', 'mine\n')
  fx.write('README.md', 'edited\n')
  const result = await act(fx, { kind: 'discard', files: await changes(fx) }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: restoring a.txt would delete the folder now at a.txt. Move it first.'])
  assert.deepEqual([read(fx, 'a.txt/mine.txt'), read(fx, 'README.md')], ['mine\n', 'edited\n'])
})

test('discard: a file standing where a folder of a deleted file was is not deleted', async () => {
  const fx = createFixture()
  fx.commit('dir/sub/in.txt', 'in\n', 'Add in')
  rmSync(join(fx.dir, 'dir/sub'), { recursive: true })
  fx.write('dir/sub', 'mine\n')
  const result = await act(fx, { kind: 'discard', files: await changes(fx) }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: restoring dir/sub/in.txt would delete the file now at dir/sub. Move it first.'])
  assert.equal(read(fx, 'dir/sub'), 'mine\n')
})

// Windows needs a privilege to make a symbolic link.
const NO_LINKS = process.platform === 'win32'

// A folder next to the repository, holding one file, and a link to it where the folder `dir` of the repository was.
function linkAway(fx: Fixture, name: string): string {
  const away = join(fx.root, 'away')
  mkdirSync(away)
  writeFileSync(join(away, name), 'mine\n')
  rmSync(join(fx.dir, 'dir'), { recursive: true })
  symlinkSync(away, join(fx.dir, 'dir'))
  return join(away, name)
}

test('discard: a link standing where a folder of a deleted file was is not deleted', { skip: NO_LINKS }, async () => {
  const fx = createFixture()
  fx.commit('dir/in.txt', 'in\n', 'Add in')
  linkAway(fx, 'other.txt')
  const files = (await changes(fx)).filter((file) => file.path === 'dir/in.txt')
  const result = await act(fx, { kind: 'discard', files }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: restoring dir/in.txt would delete the file now at dir. Move it first.'])
  assert.equal(lstatSync(join(fx.dir, 'dir')).isSymbolicLink(), true)
})

test('discard: a new file is not deleted through a folder that became a link after it was listed', { skip: NO_LINKS }, async () => {
  const fx = createFixture()
  fx.write('dir/n.txt', 'new\n')
  fx.git('add', '-N', '--', 'dir/n.txt')
  const files = await changes(fx)
  const outside = linkAway(fx, 'n.txt')
  const result = await act(fx, { kind: 'discard', files }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: dir is a file now. Look at it again before discarding.'])
  assert.equal(readFileSync(outside, 'utf8'), 'mine\n')
})

test('discard: an untracked file that became a folder after it was listed is not emptied', async () => {
  const fx = createFixture()
  fx.write('u', 'new\n')
  const files = [target('u', true)]
  rmSync(join(fx.dir, 'u'))
  fx.write('u/mine.txt', 'mine\n')
  fx.write('README.md', 'edited\n')
  const result = await act(fx, { kind: 'discard', files: [target('README.md'), ...files] }, { confirm: [true] })
  assert.deepEqual([result.ok, result.message], [false, 'Nothing was discarded: u is a folder now. Look at it again before discarding.'])
  assert.deepEqual([read(fx, 'u/mine.txt'), read(fx, 'README.md')], ['mine\n', 'edited\n'])
})

test('discard: an untracked repository, listed as a folder, stays and does not stop the rest', async () => {
  const fx = createFixture()
  fx.git('init', '-q', 'nested')
  fx.write('nested/n.txt', 'n\n')
  fx.write('u.txt', 'u\n')
  ok(await act(fx, { kind: 'discard', files: [target('nested/', true), target('u.txt', true)] }, { confirm: [true] }))
  assert.deepEqual([read(fx, 'nested/n.txt'), exists(fx, 'u.txt')], ['n\n', false])
})

test('discard: a changed submodule is a folder by nature and does not stop the rest', async () => {
  const fx = createFixture()
  const library = createFixture()
  fx.git('-c', 'protocol.file.allow=always', 'submodule', 'add', '-q', library.dir, 'sub')
  fx.git('commit', '-q', '-m', 'Add sub')
  fx.git('-C', 'sub', 'commit', '-q', '--allow-empty', '-m', 'Ahead')
  fx.write('README.md', 'edited\n')
  const files = await changes(fx)
  assert.deepEqual(files.map((file) => file.path), ['README.md', 'sub'])
  ok(await act(fx, { kind: 'discard', files }, { confirm: [true] }))
  assert.deepEqual([read(fx, 'README.md'), exists(fx, 'sub/README.md')], ['# Harbor\n', true])
})

// Windows does not allow `*` in a file name.
const NO_STAR = process.platform === 'win32'

test('a name with a `*` in it is that one file, not a pattern', { skip: NO_STAR }, async () => {
  const fx = createFixture()
  fx.commit('b.rs', 'b\n', 'Add b')
  fx.write('*.rs', 'star\n')
  fx.write('c.rs', 'c\n')
  fx.write('b.rs', 'edited\n')
  ok(await act(fx, { kind: 'stage', paths: ['*.rs'] }))
  assert.deepEqual(staged(fx), ['*.rs'])
  ok(await act(fx, { kind: 'stage', paths: ['b.rs', 'c.rs'] }))
  ok(await act(fx, { kind: 'unstage', paths: ['*.rs'] }))
  assert.deepEqual(staged(fx), ['b.rs', 'c.rs'])
  ok(await act(fx, { kind: 'unstageAll' }))

  ok(await act(fx, { kind: 'discard', files: [target('*.rs', true)] }, { confirm: [true] }))
  assert.deepEqual([exists(fx, '*.rs'), exists(fx, 'c.rs'), read(fx, 'b.rs')], [false, true, 'edited\n'])

  fx.write('*.rs', 'star\n')
  fx.git('--literal-pathspecs', 'add', '-N', '--', '*.rs')
  ok(await act(fx, { kind: 'discard', files: (await changes(fx)).filter((file) => file.path === '*.rs') }, { confirm: [true] }))
  assert.deepEqual([exists(fx, '*.rs'), read(fx, 'b.rs')], [false, 'edited\n'])

  fx.commit('[x].rs', 'x\n', 'Add a name in brackets')
  fx.write('x.rs', 'x\n')
  fx.git('add', '--', 'x.rs')
  fx.git('commit', '-q', '-m', 'Add x')
  fx.write('[x].rs', 'edited\n')
  fx.write('x.rs', 'edited\n')
  ok(await act(fx, { kind: 'discard', files: [target('[x].rs')] }, { confirm: [true] }))
  assert.deepEqual([read(fx, '[x].rs'), read(fx, 'x.rs')], ['x\n', 'edited\n'])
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

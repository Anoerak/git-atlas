import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parseDetail, parseLog } from '../src/core/git/parse-log.ts'
import { parseNameStatus, parseNumstat, totalLines, withStats } from '../src/core/git/parse-diff.ts'
import { parseRefs, parseTrack } from '../src/core/git/parse-refs.ts'
import { parseStashes } from '../src/core/git/parse-stash.ts'
import { parseStatus } from '../src/core/git/parse-status.ts'

const F = '\x1f'
const H1 = 'a'.repeat(40)
const H2 = 'b'.repeat(40)
const H3 = 'c'.repeat(40)

test('log records are split on NUL and parents on spaces', () => {
  const output = [`${H1}${F}${H2} ${H3}${F}Ada Lovelace${F}ada@example.com${F}1700000000${F}Merge feature`, `${H2}${F}${F}Grace${F}g@example.com${F}1690000000${F}Root commit`, ''].join('\0')
  const commits = parseLog(output)
  assert.equal(commits.length, 2)
  assert.deepEqual(commits[0]!.parents, [H2, H3])
  assert.equal(commits[0]!.authorTime, 1700000000)
  assert.equal(commits[1]!.parents.length, 0)
  assert.equal(commits[1]!.subject, 'Root commit')
})

test('a subject with an equals sign or tab survives', () => {
  const [commit] = parseLog(`${H1}${F}${F}A${F}a@b${F}5${F}fix: a=b\tc\0`)
  assert.equal(commit!.subject, 'fix: a=b\tc')
})

test('commit detail keeps a multi-line body', () => {
  const detail = parseDetail(`${H1}${F}${H2}${F}Ada${F}a@b${F}10${F}Subject${F}Committer${F}20${F}Line one\n\nLine three\n\0`)
  assert.equal(detail!.committerName, 'Committer')
  assert.equal(detail!.committerTime, 20)
  assert.equal(detail!.body, 'Line one\n\nLine three')
})

test('refs are told apart by namespace and annotated tags use the peeled commit', () => {
  const lines = [
    ['refs/heads/main', H1, '', 'refs/remotes/origin/main', '*', '[ahead 2, behind 1]'],
    ['refs/heads/topic', H2, '', '', ' ', ''],
    ['refs/remotes/origin/main', H1, '', '', ' ', ''],
    ['refs/remotes/origin/HEAD', H1, '', '', ' ', ''],
    ['refs/remotes/up/stream/feature', H2, '', '', ' ', ''],
    ['refs/tags/v1', H3, H1, '', ' ', ''],
    ['refs/tags/light', H2, '', '', ' ', ''],
  ].map((fields) => fields.join(F))
  const refs = parseRefs(lines.join('\n'), ['origin', 'up', 'up/stream'])
  const byName = (name: string) => refs.find((ref) => ref.name === name)!
  assert.equal(byName('main').current, true)
  assert.equal(byName('main').upstream, 'origin/main')
  assert.equal(byName('main').ahead, 2)
  assert.equal(byName('main').behind, 1)
  assert.equal(refs.some((ref) => ref.name === 'origin/HEAD'), false)
  assert.equal(byName('v1').hash, H1)
  assert.equal(byName('light').hash, H2)
  assert.equal(byName('up/stream/feature').remote, 'up/stream')
})

test('upstream tracking text is read in either order', () => {
  assert.deepEqual(parseTrack('[ahead 3]'), { ahead: 3, behind: 0 })
  assert.deepEqual(parseTrack('[behind 4]'), { ahead: 0, behind: 4 })
  assert.deepEqual(parseTrack('[ahead 1, behind 2]'), { ahead: 1, behind: 2 })
  assert.deepEqual(parseTrack('[gone]'), { ahead: 0, behind: 0 })
})

test('stash list gives the base commit and message', () => {
  const [stash] = parseStashes(`${H1}${F}${H2} ${H3}${F}stash@{0}${F}WIP on main: abc subject${F}1700000000`)
  assert.equal(stash!.base, H2)
  assert.equal(stash!.ref, 'stash@{0}')
  assert.equal(stash!.message, 'WIP on main: abc subject')
})

test('porcelain v2 status separates staged, unstaged, renamed, conflicted and untracked', () => {
  const output = [
    `# branch.oid ${H1}`,
    '# branch.head main',
    '# branch.upstream origin/main',
    '# branch.ab +2 -1',
    '1 .M N... 100644 100644 100644 h1 h2 src/a.ts',
    '1 M. N... 100644 100644 100644 h1 h2 src/with space.ts',
    '1 MM N... 100644 100644 100644 h1 h2 both.ts',
    '2 R. N... 100644 100644 100644 h1 h2 R100 new/name.ts',
    'old/name.ts',
    'u UU N... 100644 100644 100644 100644 h1 h2 h3 conflicted.ts',
    '? untracked file.txt',
    '',
  ].join('\0')
  const status = parseStatus(output)
  assert.equal(status.branch, 'main')
  assert.equal(status.upstream, 'origin/main')
  assert.equal(status.ahead, 2)
  assert.equal(status.behind, 1)
  assert.deepEqual(status.staged.map((file) => file.path), ['src/with space.ts', 'both.ts', 'new/name.ts'])
  assert.deepEqual(status.changed.map((file) => file.path), ['src/a.ts', 'both.ts'])
  assert.equal(status.staged[2]!.oldPath, 'old/name.ts')
  assert.equal(status.staged[2]!.status, 'R')
  assert.deepEqual(status.conflicted.map((file) => file.path), ['conflicted.ts'])
  assert.deepEqual(status.untracked.map((file) => file.path), ['untracked file.txt'])
})

test('a detached HEAD and an unborn branch have no branch name or hash', () => {
  assert.equal(parseStatus('# branch.oid (initial)\0# branch.head (detached)\0').branch, null)
  assert.equal(parseStatus('# branch.oid (initial)\0# branch.head main\0').headHash, null)
})

test('name-status reads renames and copies with both paths', () => {
  const files = parseNameStatus(['M', 'a.ts', 'R100', 'old.ts', 'new.ts', 'D', 'gone.ts', 'A', 'added.ts', ''].join('\0'))
  assert.deepEqual(files.map((file) => [file.status, file.path, file.oldPath]), [['M', 'a.ts', null], ['R', 'new.ts', 'old.ts'], ['D', 'gone.ts', null], ['A', 'added.ts', null]])
})

test('numstat handles plain, binary and renamed files', () => {
  const stats = parseNumstat(['3\t1\tsrc/a.ts', '-\t-\timg.png', '4\t0\t', 'old.ts', 'new.ts', ''].join('\0'))
  assert.deepEqual(stats.get('src/a.ts'), { additions: 3, deletions: 1 })
  assert.deepEqual(stats.get('img.png'), { additions: null, deletions: null })
  assert.deepEqual(stats.get('new.ts'), { additions: 4, deletions: 0 })
})

test('line stats are merged into the files and totalled', () => {
  const files = withStats(parseNameStatus(['M', 'a.ts', 'A', 'b.ts', ''].join('\0')), parseNumstat(['3\t1\ta.ts', '5\t0\tb.ts', ''].join('\0')))
  assert.deepEqual(totalLines(files), { additions: 8, deletions: 1 })
})

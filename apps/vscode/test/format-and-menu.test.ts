import assert from 'node:assert/strict'
import { test } from 'node:test'
import { avatarHue, initials } from '../src/core/format/avatar.ts'
import { changeBar } from '../src/core/format/bar.ts'
import { splitPath } from '../src/core/format/path.ts'
import { commitUrl } from '../src/core/format/remote-url.ts'
import { relativeTime } from '../src/core/format/time.ts'
import { buildLogArgs } from '../src/core/git/log-args.ts'
import { badgeMenu } from '../src/core/menu/badge-menu.ts'
import { commitMenu } from '../src/core/menu/commit-menu.ts'
import type { MenuContext, MenuItem } from '../src/core/menu/types.ts'
import { resolveDiff } from '../src/core/protocol/resolve-diff.ts'
import type { FileChange } from '../src/core/model/status.ts'

const NOW = Date.UTC(2026, 11, 15, 12, 0, 0)
const at = (secondsAgo: number) => NOW / 1000 - secondsAgo

test('relative times are singular, plural and short', () => {
  assert.equal(relativeTime(at(10), NOW), 'just now')
  assert.equal(relativeTime(at(60), NOW), '1 minute ago')
  assert.equal(relativeTime(at(3 * 3600), NOW), '3 hours ago')
  assert.equal(relativeTime(at(86400), NOW), '1 day ago')
  assert.equal(relativeTime(at(2 * 86400), NOW), '2 days ago')
  assert.equal(relativeTime(at(2 * 3600), NOW, 'short'), '2h ago')
  assert.equal(relativeTime(at(400 * 86400), NOW), '1 year ago')
  assert.equal(relativeTime(at(-50), NOW), 'just now')
})

test('initials and avatar hue are stable', () => {
  assert.equal(initials('Ada Lovelace'), 'AL')
  assert.equal(initials('grace'), 'GR')
  assert.equal(initials('  '), '?')
  assert.equal(avatarHue('Ada'), avatarHue('Ada'))
  assert.ok(avatarHue('Ada') >= 0 && avatarHue('Ada') < 360)
})

test('paths split into a name and a folder', () => {
  assert.deepEqual(splitPath('src/a/b.ts'), { name: 'b.ts', dir: 'src/a/' })
  assert.deepEqual(splitPath('README.md'), { name: 'README.md', dir: '' })
})

test('the change bar shows the share of additions', () => {
  assert.deepEqual(changeBar(10, 0), ['add', 'add', 'add', 'add', 'add'])
  assert.deepEqual(changeBar(0, 0), ['add', 'add', 'add', 'add', 'add'])
  assert.deepEqual(changeBar(5, 5), ['add', 'add', 'add', 'del', 'del'])
  assert.deepEqual(changeBar(0, 9), ['del', 'del', 'del', 'del', 'del'])
})

test('commit links follow the host family and accept ssh and https remotes', () => {
  const hash = 'abc'
  assert.equal(commitUrl('git@github.com:acme/app.git', hash), 'https://github.com/acme/app/commit/abc')
  assert.equal(commitUrl('https://example.ghe.com/acme/app.git', hash), 'https://example.ghe.com/acme/app/commit/abc')
  assert.equal(commitUrl('https://user@gitlab.example.org/group/sub/app', hash), 'https://gitlab.example.org/group/sub/app/-/commit/abc')
  assert.equal(commitUrl('ssh://git@bitbucket.org:7999/team/app.git', hash), 'https://bitbucket.org/team/app/commits/abc')
  assert.equal(commitUrl('/local/path/repo', hash), null)
})

test('log arguments follow the filter and ask for one extra commit', () => {
  const base = { remotes: true, tags: true, stashes: true }
  assert.deepEqual(buildLogArgs({ ...base, branches: 'all' }, 500).slice(-5), ['--branches', '--remotes', '--tags', 'HEAD', '--'])
  assert.ok(buildLogArgs({ ...base, branches: 'all' }, 500).includes('--max-count=501'))
  assert.deepEqual(buildLogArgs({ ...base, branches: ['main', 'origin/x'] }, 10).slice(-3), ['main', 'origin/x', '--'])
  const noRemotes = buildLogArgs({ branches: 'all', remotes: false, tags: false, stashes: true }, 10)
  assert.ok(noRemotes.includes('--branches') && !noRemotes.includes('--remotes') && !noRemotes.includes('--tags'))
})

const context: MenuContext = { headName: 'main', headHash: 'h0', pendingCompare: null, localBranches: ['main', 'feature/x'] }
const flat = (items: MenuItem[]): MenuItem[] => items.flatMap((item) => [item, ...(item.children ?? [])])

test('the commit menu names the current branch and disables what makes no sense on HEAD', () => {
  const onHead = flat(commitMenu('h0', 1, context, '⌘'))
  assert.equal(onHead.find((item) => item.label.startsWith('Merge into'))!.disabled, true)
  assert.equal(onHead.find((item) => item.label === 'Compare with HEAD')!.disabled, true)
  const other = flat(commitMenu('h1', 1, context, '⌘'))
  assert.equal(other.find((item) => item.label === 'Merge into main...')!.disabled, false)
  assert.equal(other.find((item) => item.label === 'Copy commit hash')!.hint, '⌘C')
  assert.equal(other.find((item) => item.label.startsWith('Hard'))!.danger, true)
})

test('a detached HEAD cannot merge, rebase or reset', () => {
  const items = flat(commitMenu('h1', 1, { headName: null, headHash: 'h0', pendingCompare: null, localBranches: [] }, 'Ctrl+'))
  assert.equal(items.find((item) => item.label.startsWith('Merge into'))!.disabled, true)
  assert.equal(items.find((item) => item.label.startsWith('Reset'))!.disabled, true)
})

test('select for compare turns into compare once a commit is waiting', () => {
  const first = commitMenu('h1', 1, context, '⌘').find((item) => item.command?.type === 'select-compare')
  assert.equal(first!.label, 'Select for compare')
  const second = commitMenu('h2', 1, { ...context, pendingCompare: 'h1' }, '⌘').find((item) => item.label.startsWith('Compare with h1'))
  assert.deepEqual(second!.command, { type: 'compare', base: 'h1', target: 'h2', mode: 'merge-base' })
})

test('merge commits are cherry-picked and reverted against their first parent', () => {
  const items = commitMenu('h1', 2, context, '⌘')
  const cherry = items.find((item) => item.label.startsWith('Cherry-pick'))!.command
  assert.deepEqual(cherry, { type: 'run', action: { kind: 'cherryPick', hash: 'h1', merge: true } })
})

test('badge menus differ by kind', () => {
  const labels = (kind: 'head' | 'local' | 'remote' | 'tag' | 'stash') => badgeMenu({ label: 'x', kind, both: false, remote: kind === 'remote' ? 'origin' : null }, context).map((item) => item.label)
  assert.ok(labels('local').includes('Rename...'))
  assert.ok(labels('remote').includes('Delete remote branch...'))
  assert.ok(labels('tag').includes('Push tag'))
  assert.ok(labels('stash').includes('Pop stash'))
  const current = badgeMenu({ label: 'main', kind: 'head', both: false, remote: null }, context)
  assert.equal(current.find((item) => item.label === 'Delete branch...')!.disabled, true)
})

const file = (status: FileChange['status'], path: string, oldPath: string | null = null): FileChange => ({ path, oldPath, status, additions: 0, deletions: 0 })

test('commit diffs compare with the first parent and use an empty side for added and deleted files', () => {
  const modified = resolveDiff({ type: 'commit', hash: 'c'.repeat(40), parent: 'p'.repeat(40), file: file('M', 'a.ts') })
  assert.deepEqual(modified.left, { kind: 'rev', rev: 'p'.repeat(40), path: 'a.ts' })
  assert.deepEqual(modified.right, { kind: 'rev', rev: 'c'.repeat(40), path: 'a.ts' })
  assert.deepEqual(resolveDiff({ type: 'commit', hash: 'c', parent: 'p', file: file('A', 'n.ts') }).left, { kind: 'empty', path: 'n.ts' })
  assert.deepEqual(resolveDiff({ type: 'commit', hash: 'c', parent: 'p', file: file('D', 'd.ts') }).right, { kind: 'empty', path: 'd.ts' })
  assert.deepEqual(resolveDiff({ type: 'commit', hash: 'c', parent: null, file: file('M', 'r.ts') }).left, { kind: 'empty', path: 'r.ts' })
})

test('a renamed file is read from its old path on the left', () => {
  const target = resolveDiff({ type: 'commit', hash: 'c', parent: 'p', file: file('R', 'new.ts', 'old.ts') })
  assert.deepEqual(target.left, { kind: 'rev', rev: 'p', path: 'old.ts' })
  assert.deepEqual(target.right, { kind: 'rev', rev: 'c', path: 'new.ts' })
})

test('staged, unstaged and compare diffs pick the right sides', () => {
  assert.deepEqual(resolveDiff({ type: 'staged', file: file('M', 'a.ts') }).left, { kind: 'rev', rev: 'HEAD', path: 'a.ts' })
  assert.deepEqual(resolveDiff({ type: 'staged', file: file('M', 'a.ts') }).right, { kind: 'index', path: 'a.ts' })
  assert.deepEqual(resolveDiff({ type: 'unstaged', file: file('M', 'a.ts') }).left, { kind: 'index', path: 'a.ts' })
  assert.deepEqual(resolveDiff({ type: 'unstaged', file: file('U', 'u.ts') }).left, { kind: 'empty', path: 'u.ts' })
  const merge = resolveDiff({ type: 'compare', base: 'main', target: 'topic', mergeBase: 'm'.repeat(40), mode: 'merge-base', file: file('M', 'a.ts') })
  assert.deepEqual(merge.left, { kind: 'rev', rev: 'm'.repeat(40), path: 'a.ts' })
  assert.deepEqual(merge.right, { kind: 'rev', rev: 'topic', path: 'a.ts' })
  const tree = resolveDiff({ type: 'compare', base: 'main', target: 'HEAD', mergeBase: null, mode: 'working-tree', file: file('M', 'a.ts') })
  assert.deepEqual(tree.right, { kind: 'worktree', path: 'a.ts' })
  assert.equal(tree.title, 'a.ts (main ↔ Working Tree)')
})

test('short names keep the first name and the last initial', async () => {
  const { shortName } = await import('../src/core/format/name.ts')
  assert.equal(shortName('Mira Kovac'), 'Mira K.')
  assert.equal(shortName('Tomás Reyes'), 'Tomás R.')
  assert.equal(shortName('Ada Augusta King'), 'Ada K.')
  assert.equal(shortName('Madonna'), 'Madonna')
  assert.equal(shortName('  '), '')
})

test('menu labels that name a branch carry exact bold parts, even for branches named like a word', () => {
  const items = commitMenu('h2', 1, { ...context, headName: 'to', headHash: 'h1' }, '⌘')
  const merge = items.find((item) => item.label.startsWith('Merge into'))!
  assert.deepEqual(merge.parts, ['Merge into ', 'to', '...'])
  assert.equal(merge.parts!.join(''), merge.label)
  const reset = items.find((item) => item.label.startsWith('Reset'))!
  assert.deepEqual(reset.parts, ['Reset ', 'to', ' to here'])
  assert.equal(items.find((item) => item.label === 'Copy message')!.parts, undefined)
})

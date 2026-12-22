import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildFileTree, dirPaths, visibleRows } from '../src/core/format/file-tree.ts'
import type { DirNode } from '../src/core/format/file-tree.ts'
import { DEFAULT_PREFS } from '../src/core/model/repo.ts'
import type { FileChange } from '../src/core/model/status.ts'

const file = (path: string, additions: number | null = 1, deletions: number | null = 0): FileChange => ({ path, oldPath: null, status: 'M', additions, deletions })
const names = (nodes: ReturnType<typeof buildFileTree>): string[] => nodes.map((node) => (node.kind === 'dir' ? `${node.name}/` : node.file.path))
const dirOf = (nodes: ReturnType<typeof buildFileTree>, name: string): DirNode => nodes.find((node): node is DirNode => node.kind === 'dir' && node.name === name)!

test('folders come first, then files, each by name', () => {
  const tree = buildFileTree([file('z.md'), file('b/x.ts'), file('a/x.ts'), file('a.md'), file('b/y.ts')])
  assert.deepEqual(names(tree), ['a/', 'b/', 'a.md', 'z.md'])
  assert.deepEqual(names(dirOf(tree, 'b').children), ['b/x.ts', 'b/y.ts'])
})

test('numbers in names sort as numbers', () => {
  assert.deepEqual(names(buildFileTree([file('v10.md'), file('v2.md')])), ['v2.md', 'v10.md'])
})

test('a folder that holds only one folder reads as one row', () => {
  const tree = buildFileTree([file('packages/web/dashboard/client/a.ts'), file('packages/web/dashboard/client/b.ts')])
  assert.equal(tree.length, 1)
  const [only] = tree as DirNode[]
  assert.equal(only!.name, 'packages/web/dashboard/client')
  assert.equal(only!.path, 'packages/web/dashboard/client/')
})

test('a folder with files of its own is not merged with its child', () => {
  const tree = buildFileTree([file('src/a.ts'), file('src/deep/b.ts')])
  const src = dirOf(tree, 'src')
  assert.equal(src.path, 'src/')
  assert.deepEqual(names(src.children), ['deep/', 'src/a.ts'])
})

test('the top level folder keeps its own row', () => {
  const [only] = buildFileTree([file('src/a.ts'), file('src/b.ts')]) as DirNode[]
  assert.equal(only!.name, 'src')
})

test('a folder knows its files, in the order of the list, and their totals', () => {
  const tree = buildFileTree([file('a/x.ts', 10, 2), file('b/y.ts', 1, 1), file('a/z.ts', 5, 0), file('a/bin.png', null, null)])
  const a = dirOf(tree, 'a')
  assert.deepEqual([...a.fileIndexes].sort(), [0, 2, 3])
  assert.equal(a.additions, 15)
  assert.equal(a.deletions, 2)
})

test('a folder of binary files has no totals', () => {
  const [only] = buildFileTree([file('img/a.png', null, null), file('img/b.png', null, null)]) as DirNode[]
  assert.equal(only!.additions, null)
  assert.equal(only!.deletions, null)
})

test('file rows keep their position in the original list', () => {
  const tree = buildFileTree([file('b.md'), file('a.md')])
  assert.deepEqual(tree.map((node) => (node.kind === 'file' ? node.index : -1)), [1, 0])
})

test('rows inside a folded folder are left out, and depth follows the nesting', () => {
  const tree = buildFileTree([file('src/a.ts'), file('src/deep/b.ts'), file('src/deep/c.ts'), file('top.md')])
  const all = visibleRows(tree, () => false)
  assert.deepEqual(all.map((row) => [row.node.kind === 'dir' ? row.node.name : row.node.file.path, row.depth]), [['src', 0], ['deep', 1], ['src/deep/b.ts', 2], ['src/deep/c.ts', 2], ['src/a.ts', 1], ['top.md', 0]])
  const folded = visibleRows(tree, (dir) => dir.path === 'src/deep/')
  assert.deepEqual(folded.map((row) => (row.node.kind === 'dir' ? row.node.name : row.node.file.path)), ['src', 'deep', 'src/a.ts', 'top.md'])
  assert.deepEqual(visibleRows(tree, (dir) => dir.path === 'src/').map((row) => row.depth), [0, 0])
})

test('every folder path is listed, for fold all', () => {
  const tree = buildFileTree([file('src/a.ts'), file('src/deep/b.ts'), file('docs/c.md')])
  assert.deepEqual(dirPaths(tree), ['docs/', 'src/', 'src/deep/'])
  assert.deepEqual(dirPaths(buildFileTree([file('a.md')])), [])
})

test('changed files are a list until the user chooses a tree', () => {
  assert.equal(DEFAULT_PREFS.fileView, 'list')
  const saved: Partial<typeof DEFAULT_PREFS> = { repo: 'x' }
  assert.equal({ ...DEFAULT_PREFS, ...saved }.fileView, 'list')
})

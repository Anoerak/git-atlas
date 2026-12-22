// node dump-tree.mts
// What the Git Atlas extension's own file tree code builds from a fixed list of changed files, as lines on stdout: the whole tree,
// the rows with some folders folded, and every folder path. The Swift tests run it and compare. GIT_ATLAS_EXTENSION points at the
// extension folder (default: the git-atlas folder next to this project).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../VSCode extensions/git-atlas')
const { buildFileTree, visibleRows, dirPaths } = await import(pathToFileURL(join(extension, 'src/core/format/file-tree.ts')).href)

const entries: [string, number | null, number | null][] = [
  ['README.md', 4, 1],
  ['readme-old.md', 0, 12],
  ['src/rate-limit/redis-store.ts', 41, 3],
  ['src/rate-limit/limiter.ts', 9, 9],
  ['src/rate-limit/deep/a/b/c.ts', 2, 0],
  ['src/middleware/rate-limit-headers.ts', 18, 2],
  ['src/config.ts', 1, 1],
  ['src/2.ts', 1, 0],
  ['src/10.ts', 2, 0],
  ['src/a.ts', 3, 0],
  ['src/B.ts', 5, 0],
  ['docs/guide/intro.md', null, null],
  ['docs/guide/img/logo.png', null, null],
  ['docs/guide/notes.md', 7, null],
  ['scripts/seed-quotas.ts', 60, 0],
  ['.github/workflows/ci.yml', 6, 2],
  ['a/b/c/only.ts', 1, 1],
  ['_private/x.ts', 1, 0],
  ['lib/a-b.ts', 1, 0],
  ['lib/a_b.ts', 1, 0],
  ['lib/a.b.ts', 1, 0],
  ['Lib/Zed.ts', 1, 0],
]
const files = entries.map(([path, additions, deletions]) => ({ path, status: 'M', additions, deletions }))
const tree = buildFileTree(files)

const line = (row: { node: any; depth: number }) =>
  row.node.kind === 'dir'
    ? `${row.depth} d ${row.node.name} ${row.node.path} ${row.node.fileIndexes.join(',')} ${row.node.additions ?? '-'} ${row.node.deletions ?? '-'}`
    : `${row.depth} f ${row.node.index}`

const folded = new Set(['src/rate-limit/', 'docs/guide/'])
console.log(JSON.stringify({
  entries,
  open: visibleRows(tree, () => false).map(line),
  folded: visibleRows(tree, (dir: { path: string }) => folded.has(dir.path)).map(line),
  folders: dirPaths(tree),
}))

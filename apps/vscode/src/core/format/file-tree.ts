import type { FileChange } from '../model/status.ts'

export interface FileNode {
  kind: 'file'
  file: FileChange
  // Position of the file in the list the tree was built from.
  index: number
}

export interface DirNode {
  kind: 'dir'
  // A chain of folders that each hold only the next one reads as one row: "src/rate-limit".
  name: string
  // Path of the deepest folder of the chain, with a trailing slash.
  path: string
  children: TreeNode[]
  // Every file below, in tree order.
  fileIndexes: number[]
  // Null when no file below has line counts (binary files).
  additions: number | null
  deletions: number | null
}

export type TreeNode = DirNode | FileNode

export interface TreeRow {
  node: TreeNode
  depth: number
}

interface Draft {
  name: string
  path: string
  dirs: Map<string, Draft>
  files: FileNode[]
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

function newDraft(name: string, path: string): Draft {
  return { name, path, dirs: new Map(), files: [] }
}

function sumCounts(values: (number | null)[]): number | null {
  const counted = values.filter((value): value is number => value !== null)
  return counted.length === 0 ? null : counted.reduce((total, value) => total + value, 0)
}

function childrenOf(draft: Draft): TreeNode[] {
  const dirs = [...draft.dirs.values()].map(finishDir).sort((a, b) => collator.compare(a.name, b.name))
  const files = [...draft.files].sort((a, b) => collator.compare(nameOf(a.file.path), nameOf(b.file.path)))
  return [...dirs, ...files]
}

function finishDir(draft: Draft): DirNode {
  const children = childrenOf(draft)
  const [only] = children
  if (children.length === 1 && only!.kind === 'dir') return { ...only!, name: `${draft.name}/${only!.name}` }
  return {
    kind: 'dir',
    name: draft.name,
    path: draft.path,
    children,
    fileIndexes: children.flatMap((child) => (child.kind === 'dir' ? child.fileIndexes : [child.index])),
    additions: sumCounts(children.map((child) => (child.kind === 'dir' ? child.additions : child.file.additions))),
    deletions: sumCounts(children.map((child) => (child.kind === 'dir' ? child.deletions : child.file.deletions))),
  }
}

const nameOf = (path: string): string => path.slice(path.lastIndexOf('/') + 1)

// Folders first, then files, each by name; a folder that holds only one folder is merged with it, except at the top.
export function buildFileTree(files: FileChange[]): TreeNode[] {
  const root = newDraft('', '')
  files.forEach((file, index) => {
    const parts = file.path.split('/')
    parts.pop()
    let at = root
    let path = ''
    for (const part of parts) {
      path += `${part}/`
      let next = at.dirs.get(part)
      if (!next) {
        next = newDraft(part, path)
        at.dirs.set(part, next)
      }
      at = next
    }
    at.files.push({ kind: 'file', file, index })
  })
  return childrenOf(root)
}

// The rows to draw: everything, except what sits inside a folded folder.
export function visibleRows(nodes: TreeNode[], isFolded: (dir: DirNode) => boolean, depth = 0): TreeRow[] {
  return nodes.flatMap((node): TreeRow[] => {
    if (node.kind === 'file') return [{ node, depth }]
    return [{ node, depth }, ...(isFolded(node) ? [] : visibleRows(node.children, isFolded, depth + 1))]
  })
}

export function dirPaths(nodes: TreeNode[]): string[] {
  return nodes.flatMap((node) => (node.kind === 'dir' ? [node.path, ...dirPaths(node.children)] : []))
}

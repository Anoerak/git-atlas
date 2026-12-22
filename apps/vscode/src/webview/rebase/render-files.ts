import { buildFileTree, dirPaths, visibleRows } from '../../core/format/file-tree.ts'
import type { DirNode } from '../../core/format/file-tree.ts'
import { splitPath } from '../../core/format/path.ts'
import type { FileChange } from '../../core/model/status.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { rb } from './store.ts'

const MINUS = '−'

// The files on screen, for the fold-all button.
let shown: FileChange[] = []

const counts = (additions: number | null, deletions: number | null): string => [additions ? `+${additions}` : '', deletions ? `${MINUS}${deletions}` : ''].filter(Boolean).join(' ')

function setDepth(row: HTMLElement, depth: number): void {
  row.style.setProperty('--depth', String(depth))
}

function fileRow(file: FileChange, withCounts: boolean, depth: number | null): HTMLElement {
  const row = cloneTemplate('t-rb-file')
  const { name, dir } = splitPath(file.path)
  const status = slot(row, 'status')
  status.textContent = file.status
  status.dataset.status = file.status
  slot(row, 'name').textContent = name
  slot(row, 'dir').textContent = depth === null ? dir : ''
  slot(row, 'stat').textContent = withCounts ? counts(file.additions, file.deletions) : ''
  row.title = file.path
  if (depth !== null) {
    row.classList.add('ui-rb-file--indented')
    setDepth(row, depth)
  }
  return row
}

// A folded folder shows the totals of what is inside it. Squashed results have no counts, so none are shown there either.
function dirRow(node: DirNode, depth: number, folded: boolean, withCounts: boolean): HTMLElement {
  const row = cloneTemplate('t-rb-dir')
  row.dataset.dir = node.path
  row.setAttribute('aria-expanded', String(!folded))
  row.title = node.path
  setDepth(row, depth)
  slot(row, 'name').textContent = node.name
  slot(row, 'count').textContent = String(node.fileIndexes.length)
  slot(row, 'stat').textContent = folded && withCounts ? counts(node.additions, node.deletions) : ''
  return row
}

export function foldKeys(): string[] {
  return dirPaths(buildFileTree(shown))
}

function syncTools(panel: HTMLElement): void {
  const tree = rb.fileView === 'tree'
  for (const button of panel.querySelectorAll<HTMLElement>('[data-action="rb-file-view"]')) button.classList.toggle('is-active', button.dataset.mode === rb.fileView)
  const keys = foldKeys()
  const allFolded = keys.length > 0 && keys.every((key) => rb.folded.includes(key))
  const fold = slot(panel, 'fold')
  fold.hidden = !tree || keys.length === 0
  fold.title = allFolded ? 'Expand all folders' : 'Collapse all folders'
  fold.setAttribute('aria-label', fold.title)
  setIcon(fold, allFolded ? 'unfold' : 'fold')
}

export function fillFiles(panel: HTMLElement, files: FileChange[], loaded: boolean, withCounts: boolean): void {
  shown = loaded ? files : []
  slot(panel, 'files-count').textContent = loaded ? `${files.length} ${files.length === 1 ? 'file' : 'files'}` : ''
  syncTools(panel)
  const list = slot(panel, 'files')
  if (!loaded) {
    list.replaceChildren()
    return
  }
  if (rb.fileView === 'list') {
    list.replaceChildren(...files.map((file) => fileRow(file, withCounts, null)))
    return
  }
  const isFolded = (dir: DirNode): boolean => rb.folded.includes(dir.path)
  list.replaceChildren(...visibleRows(buildFileTree(files), isFolded).map(({ node, depth }) => (node.kind === 'dir' ? dirRow(node, depth, isFolded(node), withCounts) : fileRow(node.file, withCounts, depth))))
}

import { changeBar } from '../../core/format/bar.ts'
import { buildFileTree, visibleRows } from '../../core/format/file-tree.ts'
import type { DirNode } from '../../core/format/file-tree.ts'
import { splitPath } from '../../core/format/path.ts'
import type { FileView } from '../../core/model/repo.ts'
import type { FileChange } from '../../core/model/status.ts'
import { dirKey } from '../app/dirs.ts'
import { cloneTemplate } from '../dom/template.ts'

export type FileAction = 'open' | 'discard' | 'stage' | 'unstage'

export interface FileListOptions {
  files: FileChange[]
  view: FileView
  selectedKey: string | null
  keyOf: (file: FileChange) => string
  // Hover buttons to keep on each row; none removes them.
  actions: FileAction[]
  withBar: boolean
  // Paths that would conflict in a merge: drawn with a red C.
  conflicts?: Set<string>
  // Tells this list's folders from those of the other lists, and which of them are folded.
  scope: string
  folded: ReadonlySet<string>
}

const MINUS = '−'

function fillTotals(row: HTMLElement, additions: number | null, deletions: number | null): void {
  const [added, removed] = row.querySelectorAll('.ui-file__stats > span')
  added!.textContent = additions ? `+${additions}` : ''
  removed!.textContent = deletions ? `${MINUS}${deletions}` : ''
}

function fillBar(row: HTMLElement, file: FileChange, enabled: boolean): void {
  const bar = row.querySelector<HTMLElement>('.ui-file__bar')!
  if (!enabled || file.additions === null || file.deletions === null) {
    bar.remove()
    return
  }
  bar.hidden = false
  bar.replaceChildren(
    ...changeBar(file.additions, file.deletions).map((block) => {
      const element = document.createElement('i')
      element.className = block === 'add' ? 'is-add' : 'is-del'
      return element
    }),
  )
}

function keepActions(row: HTMLElement, keep: FileAction[]): void {
  const host = row.querySelector('.ui-file__actions')!
  if (keep.length === 0) {
    host.remove()
    return
  }
  for (const button of host.querySelectorAll<HTMLElement>('[data-file-action]')) {
    if (!keep.includes(button.dataset.fileAction as FileAction)) button.remove()
  }
}

function createFileRow(file: FileChange, index: number, options: FileListOptions, depth: number): HTMLElement {
  const row = cloneTemplate('t-file')
  const { name, dir } = splitPath(file.path)
  const status = row.querySelector<HTMLElement>('.ui-file__status')!
  const conflicted = options.conflicts?.has(file.path) === true
  status.dataset.status = conflicted ? 'X' : file.status
  status.textContent = conflicted ? 'C' : file.status
  const label = row.querySelector<HTMLElement>('.ui-file__name')!
  label.textContent = name
  label.classList.toggle('is-deleted', file.status === 'D')
  row.querySelector('.ui-file__dir')!.textContent = options.view === 'list' ? dir : ''
  row.title = file.oldPath ? `${file.oldPath} → ${file.path}` : file.path
  row.dataset.index = String(index)
  row.classList.toggle('is-selected', options.selectedKey === options.keyOf(file))
  if (options.view === 'tree') {
    row.classList.add('ui-file--indented')
    row.style.setProperty('--depth', String(depth))
  }
  fillTotals(row, file.additions, file.deletions)
  fillBar(row, file, options.withBar)
  keepActions(row, options.actions)
  return row
}

// A folded folder shows its totals, since its files are out of sight, and stays marked when the selected file is inside it.
function createDirRow(node: DirNode, depth: number, folded: boolean, options: FileListOptions): HTMLElement {
  const row = cloneTemplate('t-file-dir')
  const key = dirKey(options.scope, node.path)
  row.dataset.dirKey = key
  row.dataset.dirPath = node.path
  row.setAttribute('aria-expanded', String(!folded))
  row.style.setProperty('--depth', String(depth))
  row.title = node.path
  row.querySelector('.ui-file__name')!.textContent = node.name
  row.querySelector('.ui-file__count')!.textContent = String(node.fileIndexes.length)
  fillTotals(row, folded ? node.additions : null, folded ? node.deletions : null)
  row.classList.toggle('is-selected', folded && node.fileIndexes.some((index) => options.selectedKey === options.keyOf(options.files[index]!)))
  keepActions(row, options.actions.filter((action) => action !== 'open'))
  return row
}

// Each file row carries data-index, its position in options.files, for click handling. A folder row carries data-dir-key and data-dir-path.
export function renderFileList(container: HTMLElement, options: FileListOptions): void {
  if (options.view === 'list') {
    container.replaceChildren(...options.files.map((file, index) => createFileRow(file, index, options, 0)))
    return
  }
  const isFolded = (dir: DirNode): boolean => options.folded.has(dirKey(options.scope, dir.path))
  container.replaceChildren(
    ...visibleRows(buildFileTree(options.files), isFolded).map(({ node, depth }) =>
      node.kind === 'dir' ? createDirRow(node, depth, isFolded(node), options) : createFileRow(node.file, node.index, options, depth),
    ),
  )
}

import { buildFileTree, dirPaths } from '../../core/format/file-tree.ts'
import type { FileView } from '../../core/model/repo.ts'
import type { FileChange } from '../../core/model/status.ts'
import { dirKey, setFolded } from '../app/dirs.ts'
import { savePrefsPatch } from '../app/prefs.ts'
import { state } from '../state/store.ts'
import { iconButton } from './section.ts'

// The files of one list on screen, and the scope its folders are told apart by.
export interface ScopedFiles {
  scope: string
  files: FileChange[]
}

// Folds every folder of the given lists, or unfolds them all when they are all folded already.
export function foldButton(lists: ScopedFiles[]): HTMLElement {
  const keys = lists.flatMap(({ scope, files }) => dirPaths(buildFileTree(files)).map((path) => dirKey(scope, path)))
  const allFolded = keys.length > 0 && keys.every((key) => state.collapsedDirs.includes(key))
  const button = iconButton(allFolded ? 'unfold' : 'fold', allFolded ? 'Expand all folders' : 'Collapse all folders', () => setFolded(keys, !allFolded))
  button.hidden = keys.length === 0
  return button
}

// The List and Tree buttons of a file list header, and the fold button while it is a tree.
export function viewTools(lists: ScopedFiles[]): HTMLElement[] {
  const toggle = (mode: FileView, icon: string, title: string): HTMLElement => {
    const button = iconButton(icon, title, () => savePrefsPatch({ fileView: mode }))
    button.classList.toggle('is-active', state.prefs.fileView === mode)
    return button
  }
  return [toggle('list', 'list', 'List view'), toggle('tree', 'tree', 'Tree view'), ...(state.prefs.fileView === 'tree' ? [foldButton(lists)] : [])]
}

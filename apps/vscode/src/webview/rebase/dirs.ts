import { foldKeys } from './render-files.ts'
import { patch, rb } from './store.ts'

export function toggleDir(path: string): void {
  patch({ folded: rb.folded.includes(path) ? rb.folded.filter((item) => item !== path) : [...rb.folded, path] })
}

// Folds every folder of the list, or unfolds them all when they are all folded already.
export function foldAll(): void {
  const keys = foldKeys()
  const allFolded = keys.every((key) => rb.folded.includes(key))
  patch({ folded: allFolded ? rb.folded.filter((key) => !keys.includes(key)) : [...new Set([...rb.folded, ...keys])] })
}

// The list is drawn again after a change, so the row is found again and focused.
function focusDir(path: string): void {
  setTimeout(() => document.querySelector<HTMLElement>(`[data-dir="${CSS.escape(path)}"]`)?.focus(), 0)
}

// Enter and Space fold or unfold a folder row; the right arrow unfolds it and the left arrow folds it. Returns whether the key was used.
export function handleDirKey(event: KeyboardEvent, row: HTMLElement): boolean {
  if (event.target !== row || event.altKey) return false
  const path = row.dataset.dir!
  const open = row.getAttribute('aria-expanded') === 'true'
  if (!(event.key === 'Enter' || event.key === ' ' || (event.key === 'ArrowRight' && !open) || (event.key === 'ArrowLeft' && open))) return false
  event.preventDefault()
  toggleDir(path)
  focusDir(path)
  return true
}

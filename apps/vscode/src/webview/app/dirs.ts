import { state, update } from '../state/store.ts'

const DIR_ROW = '.ui-file--dir'
const KEY_TOGGLES = new Set(['Enter', ' '])

// Folders are told apart per list, so a folder folded in one commit stays open in another list.
export const dirKey = (scope: string, path: string): string => `${scope}|${path}`

export function toggleDir(key: string): void {
  const folded = state.collapsedDirs
  update({ collapsedDirs: folded.includes(key) ? folded.filter((item) => item !== key) : [...folded, key] })
}

// Folds or unfolds a set of folders at once.
export function setFolded(keys: string[], fold: boolean): void {
  const rest = state.collapsedDirs.filter((item) => !keys.includes(item))
  update({ collapsedDirs: fold ? [...rest, ...keys] : rest })
}

// A click on a folder row folds or unfolds it. The row's own action buttons stay with the list that has them.
export function handleDirClick(event: Event): boolean {
  const target = event.target as Element
  const row = target.closest<HTMLElement>(DIR_ROW)
  if (!row || target.closest('[data-file-action]')) return false
  toggleDir(row.dataset.dirKey!)
  return true
}

// The list is drawn again after a change, so the row is found again and focused.
function focusDir(key: string): void {
  setTimeout(() => document.querySelector<HTMLElement>(`[data-dir-key="${CSS.escape(key)}"]`)?.focus(), 0)
}

export function installDirKeys(): void {
  document.addEventListener('keydown', (event) => {
    const row = event.target instanceof Element && event.target.matches(DIR_ROW) ? (event.target as HTMLElement) : null
    if (!row || event.metaKey || event.ctrlKey || event.altKey) return
    const key = row.dataset.dirKey!
    const open = row.getAttribute('aria-expanded') === 'true'
    if (KEY_TOGGLES.has(event.key) || (event.key === 'ArrowRight' && !open) || (event.key === 'ArrowLeft' && open)) {
      event.preventDefault()
      toggleDir(key)
      focusDir(key)
    }
  })
}

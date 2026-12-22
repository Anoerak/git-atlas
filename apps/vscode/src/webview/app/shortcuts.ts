import { WIP_HASH } from '../../core/model/graph.ts'
import { state } from '../state/store.ts'
import { closeSettings } from './settings.ts'
import { copyText } from './copy.ts'
import { perform } from './perform.ts'
import { togglePin } from './pins-flow.ts'
import { closeSearch, focusSearch, moveHit, revealSelectedHit } from './search.ts'
import { hasModifier } from './platform.ts'

const isTyping = (target: EventTarget | null): boolean => target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement

function onSearchKey(event: KeyboardEvent): void {
  if (event.key === 'Enter') {
    event.preventDefault()
    revealSelectedHit()
  } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault()
    moveHit(event.key === 'ArrowDown' ? 1 : -1)
  } else if (event.key === 'Escape') closeSearch()
}

function onGraphKey(event: KeyboardEvent): void {
  const hash = state.selected
  if (!hash || hash === WIP_HASH) return
  if (event.key === 'b' && !event.metaKey && !event.ctrlKey) void perform({ kind: 'createBranch', from: hash })
  else if (event.key === 'p' && !event.metaKey && !event.ctrlKey) togglePin(hash)
  else if (event.key === 't' && !event.metaKey && !event.ctrlKey) void perform({ kind: 'createTag', at: hash })
  else if (event.key === 'c' && hasModifier(event) && !window.getSelection()?.toString()) void copyText(hash)
}

export function installShortcuts(): void {
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && state.settingsOpen && !state.mergeDialog && !state.notesDialog) closeSettings()
    else if (event.key === 'f' && hasModifier(event)) {
      event.preventDefault()
      focusSearch()
    } else if (isTyping(event.target)) {
      if ((event.target as HTMLElement).dataset.slot === 'search') onSearchKey(event)
    } else onGraphKey(event)
  })
}

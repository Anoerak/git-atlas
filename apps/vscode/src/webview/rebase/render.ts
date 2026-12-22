import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { isDragging } from './drag.ts'
import { renderBottom } from './render-bottom.ts'
import { renderPanel } from './render-panel.ts'
import { createRows } from './render-rows.ts'
import { renderToolbar } from './render-toolbar.ts'
import { rb } from './store.ts'

function showEmpty(title: string, text: string): void {
  const box = cloneTemplate('t-rb-empty')
  slot(box, 'title').textContent = title
  slot(box, 'text').textContent = text
  byId('rb-empty').replaceChildren(box)
}

export function render(): void {
  renderToolbar()
  const empty = byId('rb-empty')
  const main = byId('rb-main')
  if (rb.loadError || !rb.source) {
    empty.hidden = false
    main.hidden = true
    if (rb.loadError) showEmpty('Nothing to rebase', rb.loadError)
    else showEmpty('Reading the commits', 'Looking at what the branch holds above the base.')
    return
  }
  empty.hidden = true
  main.hidden = false
  if (!isDragging()) byId('rb-rows').replaceChildren(...createRows())
  renderPanel()
  renderBottom()
}

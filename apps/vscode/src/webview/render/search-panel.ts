import { describeSearchFoot } from '../../core/search/describe.ts'
import { revealCommit } from '../app/reveal.ts'
import { selectCommit } from '../app/loader.ts'
import { byId, cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { createHit, syncHitSelection } from './search-hit.ts'

type SearchStatus = 'off' | 'open' | 'active'

const status = (): SearchStatus => (!state.search.open ? 'off' : state.search.text.trim() === '' ? 'open' : 'active')

function message(title: string, text: string): HTMLElement {
  const box = cloneTemplate('t-empty')
  slot(box, 'title').textContent = title
  slot(box, 'text').textContent = text
  return box
}

function hitRows(): Node[] {
  const { result, ran } = state.search
  const rows = new Map((state.graph?.rows ?? []).map((row) => [row.hash, row]))
  const now = Date.now()
  const nodes: Node[] = []
  let dividerShown = false
  for (const hit of result?.hits ?? []) {
    const row = rows.get(hit.hash)
    if (!row && state.graph && !dividerShown) {
      nodes.push(cloneTemplate('t-results-divider'))
      dividerShown = true
    }
    nodes.push(createHit(hit, { query: ran, row, graphLoaded: state.graph !== null, mode: state.mode, selected: hit.hash === state.selected, now, dates: state.dates }))
  }
  return nodes
}

function listContent(): Node[] {
  const { result, loading } = state.search
  if (!result) return loading ? [message('Searching...', 'Looking through the whole history.')] : []
  if (result.error) return [message('This search cannot run', result.error)]
  if (result.hits.length === 0) return [message('No commits match', 'Try another word, or another kind of search.')]
  return hitRows()
}

export function initSearchPanel(): void {
  const host = byId('search-host')
  host.append(cloneFragment('t-search-results'))
  const list = slot(host, 'list')
  const foot = slot(host, 'foot')
  const app = byId('app')

  const render = () => {
    const current = status()
    app.dataset.search = current
    host.hidden = current !== 'active'
    if (current !== 'active') return
    list.replaceChildren(...listContent())
    list.classList.toggle('is-loading', state.search.loading)
    foot.textContent = describeSearchFoot(state.search.result)
  }
  const syncSelection = () => {
    for (const element of list.querySelectorAll<HTMLElement>('.ui-hit')) syncHitSelection(element, element.dataset.hash === state.selected)
    list.querySelector('.is-selected')?.scrollIntoView({ block: 'nearest' })
  }

  list.addEventListener('click', (event) => {
    const target = event.target as Element
    const hit = target.closest<HTMLElement>('.ui-hit')
    if (!hit?.dataset.hash || target.closest('[data-action]')) return
    if (state.mode === 'wide') void revealCommit(hit.dataset.hash)
    else selectCommit(hit.dataset.hash)
  })
  watch(['search', 'graph', 'mode', 'avatarBase', 'dates'], render)
  watch(['selected'], syncSelection)
  render()
}

import { formatClock } from '../../core/pr/format/age.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { setPrText } from '../app/pr-flow.ts'
import { state, watch } from '../state/store.ts'
import { chipActive, chipTitle, chipValue, INBOX_KEYS, PR_KEYS } from './prs-facets.ts'
import type { FacetKey } from './prs-facets.ts'
import { inboxTabs } from './prs-tabs.ts'

let bar: HTMLElement

function chip(key: FacetKey): HTMLElement {
  const element = cloneTemplate('t-prs-chip')
  element.dataset.key = key
  element.querySelector('.ui-facet__name')!.textContent = `${chipTitle(key)}:`
  element.querySelector('.ui-facet__value')!.textContent = chipValue(key)
  element.classList.toggle('is-active', chipActive(key))
  element.title = `Filter by ${chipTitle(key).toLowerCase()}`
  return element
}

function tab(item: ReturnType<typeof inboxTabs>[number]): HTMLElement {
  const element = cloneTemplate('t-prs-tab')
  element.dataset.tab = item.id
  element.classList.toggle('is-active', item.active)
  element.setAttribute('aria-checked', String(item.active))
  element.querySelector('span')!.textContent = item.label
  const count = element.querySelector<HTMLElement>('i')!
  count.hidden = item.count === 0
  count.textContent = String(item.count)
  return element
}

function sync(): void {
  if (!bar) return
  const inbox = state.page === 'inbox'
  const data = inbox ? state.pr.inbox : state.pr.pr
  slot(bar, 'host').textContent = state.pr.pr.host || 'GitHub'
  slot(bar, 'tabs').replaceChildren(...(inbox ? inboxTabs().map(tab) : []))
  slot(bar, 'chips').replaceChildren(...(inbox ? INBOX_KEYS : PR_KEYS).map(chip))
  slot(bar, 'search-box').hidden = inbox
  const input = slot<HTMLInputElement>(bar, 'search')
  if (input.value !== state.prText) input.value = state.prText
  const when = data.fetchedAt
  slot(bar, 'fresh').textContent = when ? `Updated ${formatClock(new Date(when))}` : ''
  slot(bar, 'filter').classList.toggle('is-active', data.filterSummary !== null)
  slot(bar, 'done-all').hidden = !inbox
  slot(bar, 'editor').hidden = state.mode === 'wide'
}

export function initBar(): void {
  bar = cloneTemplate('t-prs-bar')
  byId('prs-bar').append(bar)
  slot<HTMLInputElement>(bar, 'search').addEventListener('input', (event) => setPrText((event.target as HTMLInputElement).value))
  watch(['pr', 'page', 'mode', 'prText'], sync)
  sync()
}

export const syncBar = sync

import { WIP_HASH } from '../../core/model/graph.ts'
import { commitCard } from '../app/cards.ts'
import { clearFocus, planFocus, setFocus } from '../app/focus.ts'
import type { FocusPlan } from '../app/focus.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createCommitCard } from './commit-card.ts'
import { clearFloating, placeFloating } from './floating.ts'

const FOCUS_DELAY_MS = 150
// The menu is built after a short wait for the commit's facts; until it is there, rows that redraw under the pointer must not raise a card.
const MENU_SETTLE_MS = 600
const CARD_SELECTOR = '.ui-card'
const TIP_SELECTOR = '.ui-tip2'

let cardTimer: ReturnType<typeof setTimeout> | undefined
let focusTimer: ReturnType<typeof setTimeout> | undefined
let cardHash: string | null = null
let menuPending = false

function hideCard(): void {
  clearTimeout(cardTimer)
  cardHash = null
  clearFloating(CARD_SELECTOR)
}

function cancelPreview(): void {
  clearTimeout(focusTimer)
  clearFloating(TIP_SELECTOR)
  if (state.focus && !state.focus.kept) clearFocus()
}

function showCard(hash: string, row: HTMLElement, x: number): void {
  cardHash = hash
  cardTimer = setTimeout(() => {
    void commitCard(hash)
      .then((data) => {
        if (cardHash === hash) placeFloating(createCommitCard(data, Date.now()), row.getBoundingClientRect(), x)
      })
      .catch(() => undefined)
  }, state.settings.hoverDelay)
}

function badgeOf(row: HTMLElement | null, badge: HTMLElement) {
  const hash = row?.dataset.hash
  const record = state.graph?.rows.find((item) => item.hash === hash)
  return record ? { row: record, badge: record.badges[Number(badge.dataset.badge)] } : null
}

function focusTip(plan: FocusPlan): HTMLElement {
  const tip = cloneTemplate('t-focus-tip')
  slot(tip, 'title').textContent = `Focus ${plan.focus.label}`
  const noun = plan.count === 1 ? 'commit' : 'commits'
  slot(tip, 'text').textContent = `${plan.count} ${noun}${plan.base ? ` since ${plan.base}` : ''} · click to keep`
  return tip
}

function previewFocus(row: HTMLElement | null, badgeElement: HTMLElement): void {
  if (state.focus?.kept) return
  const found = badgeOf(row, badgeElement)
  if (!found?.badge || state.focus?.label === found.badge.label) return
  clearTimeout(focusTimer)
  focusTimer = setTimeout(() => {
    const plan = planFocus(found.badge!, found.row.hash, false)
    if (!plan) return
    setFocus(plan.focus)
    clearFloating(TIP_SELECTOR)
    placeFloating(focusTip(plan), badgeElement.getBoundingClientRect(), badgeElement.getBoundingClientRect().left)
  }, FOCUS_DELAY_MS)
}

// A click on a branch label keeps its focus until Esc; a second click on the same label lets go.
function keepFocus(row: HTMLElement | null, badgeElement: HTMLElement): void {
  // A preview still waiting on its delay would otherwise replace the kept focus.
  clearTimeout(focusTimer)
  const found = badgeOf(row, badgeElement)
  if (!found?.badge) return
  if (state.focus?.kept && state.focus.label === found.badge.label) {
    clearFocus()
    return
  }
  const plan = planFocus(found.badge, found.row.hash, true)
  if (!plan) return
  clearFloating(TIP_SELECTOR)
  setFocus(plan.focus)
}

export function initGraphHover(scroller: HTMLElement): void {
  scroller.addEventListener('mouseover', (event) => {
    const target = event.target as Element
    const row = target.closest<HTMLElement>('.ui-row')
    const badge = target.closest<HTMLElement>('[data-badge]')
    if (badge && row) {
      hideCard()
      previewFocus(row, badge)
      return
    }
    cancelPreview()
    const hash = row?.dataset.hash
    if (!row || row.classList.contains('ui-row--run') || !hash || hash === WIP_HASH) {
      hideCard()
      return
    }
    // Selecting a row can rebuild the list under a still pointer, which would raise a card over the menu that was just opened.
    if (hash === cardHash || !state.settings.hoverCards || menuPending || byId('menu-host').childElementCount > 0) return
    hideCard()
    showCard(hash, row, event.clientX)
  })
  scroller.addEventListener('mouseleave', () => {
    hideCard()
    cancelPreview()
  })
  scroller.addEventListener('click', (event) => {
    const badge = (event.target as Element).closest<HTMLElement>('[data-badge]')
    if (badge) keepFocus(badge.closest<HTMLElement>('.ui-row'), badge)
  })
  for (const type of ['scroll', 'mousedown', 'contextmenu', 'keydown'] as const) scroller.addEventListener(type, hideCard, { passive: true })
  // The menu replaces the focus tip and the card; a kept focus stays.
  scroller.addEventListener(
    'contextmenu',
    () => {
      cancelPreview()
      menuPending = true
      setTimeout(() => (menuPending = false), MENU_SETTLE_MS)
    },
    { passive: true },
  )
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && state.focus) clearFocus()
  })
}

import { RUN_LENGTH, clampTo, stepBy } from '../../core/settings/ranges.ts'
import { onAction } from '../dom/actions.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { savePrefsPatch, toggleFirstParent } from '../app/prefs.ts'
import { state, watch } from '../state/store.ts'
import { clearFloating, placeFloating } from './floating.ts'

const SELECTOR = '.ui-popover'
type Option = 'firstParent' | 'collapseRuns' | 'separators'

let anchor: HTMLElement | null = null

const isOpen = (): boolean => document.querySelector(SELECTOR) !== null

function valueOf(option: Option): boolean {
  return option === 'firstParent' ? state.prefs.filter.firstParent === true : state.prefs[option]
}

function sync(): void {
  const popover = document.querySelector<HTMLElement>(SELECTOR)
  if (!popover) return
  for (const toggle of popover.querySelectorAll<HTMLElement>('[data-option]')) toggle.setAttribute('aria-checked', String(valueOf(toggle.dataset.option as Option)))
  slot(popover, 'run-length').textContent = String(state.prefs.runLength)
  popover.classList.toggle('is-off', !state.prefs.collapseRuns)
}

export function closeViewOptions(): void {
  clearFloating(SELECTOR)
  anchor = null
}

function open(button: HTMLElement): void {
  const popover = cloneTemplate('t-view-popover')
  const box = button.getBoundingClientRect()
  anchor = button
  placeFloating(popover, box, box.right - popover.offsetWidth)
  sync()
  // Placed once its width is known, so the right edge lines up with the button.
  const width = popover.getBoundingClientRect().width
  popover.style.left = `${Math.max(8, Math.min(box.right - width, window.innerWidth - width - 8))}px`
}

export function initViewPopover(): void {
  onAction('view-options', (element) => {
    if (isOpen() && anchor === element) closeViewOptions()
    else {
      closeViewOptions()
      open(element)
    }
  })
  onAction('view-option', (element) => {
    const option = element.dataset.option as Option
    if (option === 'firstParent') toggleFirstParent()
    else savePrefsPatch({ [option]: !state.prefs[option] })
  })
  onAction('run-length', (element) => {
    const step = Number(element.dataset.step) as -1 | 1
    savePrefsPatch({ runLength: clampTo(RUN_LENGTH, stepBy(RUN_LENGTH, state.prefs.runLength, step)) })
  })
  watch(['prefs'], sync)
  document.addEventListener('mousedown', (event) => {
    const target = event.target as Element
    if (isOpen() && !target.closest(SELECTOR) && !target.closest('[data-action="view-options"]')) closeViewOptions()
  })
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && isOpen()) closeViewOptions()
  })
}

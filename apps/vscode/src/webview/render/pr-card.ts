import { reviewText } from '../../core/pr/format/pr-view-text.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { checksDetail, conflicts, stateIcon } from './pr-format.ts'

// In the details of a commit that is the tip of a branch with an open pull request.
export function createPrCard(row: PrRow): HTMLElement {
  const element = cloneTemplate('t-pr-card')
  const state = element.querySelector<HTMLElement>('.ui-prins__state')!
  state.classList.add(`ui-prstate--${row.state}`)
  setIcon(state.querySelector('.ui-icon')!, stateIcon(row))
  slot(element, 'number').textContent = `#${row.number}`
  slot(element, 'title').textContent = row.title
  const facts = [checksDetail(row), reviewText(row.review), ...(conflicts(row) ? ['has conflicts'] : []), `updated ${row.age} ago`]
  slot(element, 'facts').textContent = facts.join(' · ')
  for (const button of element.querySelectorAll<HTMLElement>('[data-action]')) button.dataset.id = row.id
  return element
}

import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { cloneTemplate, setIcon } from '../dom/template.ts'
import { checksIcon, stateIcon, stateText } from './pr-format.ts'

// "#421" with the state of the pull request and of its checks, next to the branch it belongs to.
export function createPrChip(row: PrRow): HTMLElement {
  const element = cloneTemplate('t-pr-chip')
  element.dataset.id = row.id
  element.title = `${row.title}: ${stateText(row)}. Click to see it in Pull requests.`
  const icons = element.querySelectorAll<SVGElement>('.ui-icon')
  icons[0]!.classList.add(`ui-prstate--${row.state}`)
  setIcon(icons[0]!, stateIcon(row))
  element.querySelector('b')!.textContent = `#${row.number}`
  icons[1]!.classList.add(`ui-ci--${row.checks}`)
  setIcon(icons[1]!, checksIcon(row))
  return element
}

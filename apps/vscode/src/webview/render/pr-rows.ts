import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { checksCount, checksIcon, reviewShort, rowNote, stateIcon } from './pr-format.ts'

function mark(element: HTMLElement, row: PrRow, selected: boolean): void {
  element.dataset.id = row.id
  element.title = row.tooltip
  element.classList.toggle('is-selected', selected)
  element.setAttribute('aria-selected', String(selected))
}

function fillNote(element: HTMLElement, row: PrRow): void {
  const note = slot(element, 'note')
  note.textContent = rowNote(row)
  note.hidden = note.textContent === ''
}

export function createGroup(title: string, count: number): HTMLElement {
  const element = cloneTemplate('t-pr-group')
  slot(element, 'title').textContent = title
  slot(element, 'count').textContent = String(count)
  return element
}

// One line of the table in an editor tab.
export function createTableRow(row: PrRow, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-pr-tr')
  mark(element, row, selected)
  const state = element.querySelector<HTMLElement>('.ui-prtr__c-state')!
  state.className = `ui-prtr__c-state ui-prstate--${row.state}`
  setIcon(state.querySelector('.ui-icon')!, stateIcon(row))
  slot(element, 'number').textContent = `#${row.number}`
  slot(element, 'title').textContent = row.title
  fillNote(element, row)
  slot(element, 'repo').textContent = row.repoLabel
  slot(element, 'author').textContent = row.author
  fillAvatar(slot(element, 'avatar'), row.author, '')
  slot(element, 'review').textContent = reviewShort(row)
  slot(element, 'review').dataset.review = row.review
  const checks = element.querySelector<HTMLElement>('.ui-prtr__c-checks')!
  checks.className = `ui-prtr__c-checks ui-ci--${row.checks}`
  setIcon(checks.querySelector('.ui-icon')!, checksIcon(row))
  slot(element, 'checks').textContent = checksCount(row)
  slot(element, 'updated').textContent = row.age
  return element
}

// Two lines for the side bar: the title and its checks, then who, where and how long ago.
export function createCompactRow(row: PrRow, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-pr-row')
  mark(element, row, selected)
  const state = element.querySelector<HTMLElement>('.ui-prrow__state')!
  state.className = `ui-prrow__state ui-prstate--${row.state}`
  setIcon(state.querySelector('.ui-icon')!, stateIcon(row))
  slot(element, 'title').textContent = row.title
  const ci = element.querySelector<HTMLElement>('.ui-prrow__ci')!
  ci.className = `ui-prrow__ci ui-ci--${row.checks}`
  setIcon(ci.querySelector('.ui-icon')!, checksIcon(row))
  const who = slot(element, 'who')
  who.hidden = !row.showAuthor
  slot(element, 'author').textContent = row.author
  fillAvatar(slot(element, 'avatar'), row.author, '')
  slot(element, 'ref').textContent = `${row.repoLabel} #${row.number}`
  fillNote(element, row)
  slot(element, 'updated').textContent = row.age
  return element
}

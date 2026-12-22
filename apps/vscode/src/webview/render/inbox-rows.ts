import type { InboxItem } from '../../core/pr/view/inbox-page.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { kindIcon } from './pr-format.ts'

function mark(element: HTMLElement, item: InboxItem, selected: boolean): void {
  element.dataset.id = item.id
  element.title = `${item.typeText}: ${item.title}`
  element.classList.toggle('is-selected', selected)
  element.classList.toggle('is-unread', item.unread)
  element.setAttribute('aria-selected', String(selected))
  // A read thread has nothing to mark as read.
  for (const button of element.querySelectorAll<HTMLElement>('[data-action="in-read"]')) button.hidden = !item.unread
}

const subject = (item: InboxItem): string => (item.number === null ? item.repoLabel : `${item.repoLabel} #${item.number}`)

export function createInboxTableRow(item: InboxItem, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-in-tr')
  mark(element, item, selected)
  setIcon(element.querySelector('.ui-intr__c-kind .ui-icon')!, kindIcon(item))
  slot(element, 'repo').textContent = item.repoLabel
  slot(element, 'title').textContent = item.title
  slot(element, 'reason').textContent = item.reasonText
  slot(element, 'updated').textContent = item.age
  return element
}

export function createInboxCompactRow(item: InboxItem, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-in-row')
  mark(element, item, selected)
  setIcon(element.querySelector('.ui-inrow__kind .ui-icon')!, kindIcon(item))
  slot(element, 'title').textContent = item.title
  slot(element, 'updated').textContent = item.age
  slot(element, 'ref').textContent = subject(item)
  slot(element, 'reason').textContent = item.reasonText
  return element
}

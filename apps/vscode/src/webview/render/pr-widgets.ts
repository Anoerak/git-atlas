import type { MenuItem } from '../../core/menu/types.ts'
import { runMenuCommand } from '../app/menu-commands.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { showMenu } from './context-menu.ts'

export function chip(text: string, tone = ''): HTMLElement {
  const element = document.createElement('span')
  element.className = `ui-tagchip${tone ? ` ui-tagchip--${tone}` : ''}`
  element.textContent = text
  return element
}

export function fact(name: string, value: string): HTMLElement {
  const element = cloneTemplate('t-pr-fact')
  element.querySelector('.ui-prfact__name')!.textContent = name
  element.querySelector('.ui-prfact__value')!.textContent = value
  return element
}

export function button(label: string, icon: string, run: () => void, options: { primary?: boolean; disabled?: boolean; title?: string } = {}): HTMLElement {
  const element = cloneTemplate('t-pr-button') as HTMLButtonElement
  setIcon(element.querySelector('.ui-icon')!, icon)
  element.querySelector('span')!.textContent = label
  element.classList.toggle('ui-button--primary', options.primary === true)
  element.disabled = options.disabled === true
  if (options.title) element.title = options.title
  element.addEventListener('click', run)
  return element
}

export function iconButton(icon: string, title: string, run: (event: MouseEvent) => void): HTMLElement {
  const element = cloneTemplate('t-pr-icon-button')
  setIcon(element.querySelector('.ui-icon')!, icon)
  element.title = title
  element.setAttribute('aria-label', title)
  element.addEventListener('click', run)
  return element
}

export function moreMenu(anchor: MouseEvent, items: MenuItem[]): void {
  const rect = (anchor.currentTarget as HTMLElement).getBoundingClientRect()
  showMenu(items, rect.left, rect.bottom + 4, runMenuCommand)
}

// A line of an inspector or side column: a small icon, a name and something on the right.
export function listRow(icon: string, tone: string, name: string, tail: string): HTMLElement {
  const element = cloneTemplate('t-pr-listrow')
  setIcon(element.querySelector('.ui-icon')!, icon)
  element.dataset.tone = tone
  slot(element, 'name').textContent = name
  slot(element, 'tail').textContent = tail
  return element
}

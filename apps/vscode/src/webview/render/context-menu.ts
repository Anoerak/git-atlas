import type { MenuItem } from '../../core/menu/types.ts'
import type { MenuCommand } from '../../core/menu/types.ts'
import { byId, cloneTemplate } from '../dom/template.ts'
import { fitLabels } from './menu-fit.ts'

type CommandHandler = (command: MenuCommand) => void

const VIEWPORT_MARGIN = 6
const stack: HTMLElement[] = []
let onCommand: CommandHandler = () => {}

function place(menu: HTMLElement, x: number, y: number): void {
  menu.style.left = '0px'
  menu.style.top = '0px'
  fitLabels(menu)
  const box = menu.getBoundingClientRect()
  menu.style.left = `${Math.max(VIEWPORT_MARGIN, Math.min(x, window.innerWidth - box.width - VIEWPORT_MARGIN))}px`
  menu.style.top = `${Math.max(VIEWPORT_MARGIN, Math.min(y, window.innerHeight - box.height - VIEWPORT_MARGIN))}px`
}

function closeFrom(depth: number): void {
  while (stack.length > depth) stack.pop()?.remove()
}

export function closeMenu(): void {
  closeFrom(0)
}

function fillLabel(label: Element, item: MenuItem): void {
  if (!item.parts) {
    label.textContent = item.label
    ;(label as HTMLElement).dataset.full = item.label
    return
  }
  const [before, branch, after] = item.parts
  const strong = document.createElement('b')
  strong.textContent = branch
  strong.dataset.full = branch
  label.replaceChildren(before, strong, after)
}

function buildItem(item: MenuItem, depth: number): HTMLElement {
  const element = cloneTemplate('t-menu-item')
  fillLabel(element.querySelector('.ui-menu__label')!, item)
  element.classList.toggle('is-danger', item.danger === true)
  element.classList.toggle('is-disabled', item.disabled === true)
  if (item.hint) {
    const hint = element.querySelector<HTMLElement>('.ui-menu__hint')!
    hint.textContent = item.hint
    hint.hidden = false
  }
  if (item.children) element.querySelector('.ui-menu__arrow')!.removeAttribute('hidden')
  element.addEventListener('mouseenter', () => {
    closeFrom(depth + 1)
    if (!item.children || item.disabled) return
    const box = element.getBoundingClientRect()
    openMenu(item.children, box.right - 2, box.top - 5, depth + 1)
  })
  element.addEventListener('click', () => {
    if (item.disabled || item.children || !item.command) return
    const command = item.command
    closeMenu()
    onCommand(command)
  })
  return element
}

function openMenu(items: MenuItem[], x: number, y: number, depth: number, heading = ''): void {
  const menu = cloneTemplate('t-menu')
  if (heading !== '') {
    const element = cloneTemplate('t-menu-heading')
    element.textContent = heading
    menu.append(element)
  }
  for (const item of items) {
    if (item.separator) menu.append(cloneTemplate('t-menu-separator'))
    menu.append(buildItem(item, depth))
  }
  byId('menu-host').append(menu)
  stack.push(menu)
  place(menu, x, y)
}

export function showMenu(items: MenuItem[], x: number, y: number, handler: CommandHandler, heading = ''): void {
  closeMenu()
  onCommand = handler
  openMenu(items, x, y, 0, heading)
}

export function initMenuDismissal(): void {
  document.addEventListener('mousedown', (event) => {
    if (stack.length > 0 && !(event.target as Element).closest('.ui-menu')) closeMenu()
  })
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') closeMenu()
  })
  window.addEventListener('blur', closeMenu)
  window.addEventListener('resize', closeMenu)
}

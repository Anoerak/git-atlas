import { ACTION_LIST } from '../../core/rebase/actions.ts'
import type { RebaseAction } from '../../core/model/rebase.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { changeAction } from './edit.ts'
import { rb } from './store.ts'

const EDGE = 8
const GAP = 4
let current: string | null = null

export function closePicker(): void {
  byId('menu-host').replaceChildren()
  current = null
}

export const pickerOpen = (): boolean => current !== null

// The list of what can happen to a commit, under its action button.
export function openPicker(hash: string, anchor: HTMLElement): void {
  closePicker()
  const action = rb.plan?.actions[hash]
  if (!action) return
  current = hash
  const picker = cloneTemplate('t-rb-picker')
  const items = ACTION_LIST.map((info) => {
    const item = cloneTemplate('t-rb-picker-item')
    item.dataset.action = 'rb-set-action'
    item.dataset.value = info.action
    item.classList.toggle('is-current', info.action === action)
    item.classList.toggle('is-danger', info.action === 'drop')
    setIcon(slot(item, 'icon'), info.icon)
    slot(item, 'label').textContent = info.label
    slot(item, 'hint').textContent = info.hint
    slot(item, 'key').textContent = info.key
    return item
  })
  const drop = items.pop()!
  const rule = document.createElement('hr')
  slot(picker, 'items').replaceChildren(...items, rule, drop)
  byId('menu-host').append(picker)
  const rect = anchor.getBoundingClientRect()
  const { width, height } = picker.getBoundingClientRect()
  picker.style.left = `${Math.max(EDGE, Math.min(rect.left, window.innerWidth - width - EDGE))}px`
  const below = rect.bottom + GAP
  picker.style.top = `${below + height + EDGE > window.innerHeight ? Math.max(EDGE, rect.top - GAP - height) : below}px`
}

export function chooseAction(value: string | undefined): void {
  const hash = current
  closePicker()
  if (hash && ACTION_LIST.some((info) => info.action === value)) changeAction(hash, value as RebaseAction)
}

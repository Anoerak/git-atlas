import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'

export interface DialogFrame {
  root: HTMLElement
  title: HTMLElement
  sub: HTMLElement
  body: HTMLElement
  foot: HTMLElement
}

const FOCUSABLE = 'button:not(:disabled), input:not(:disabled), select:not(:disabled), [tabindex="0"]'

let opener: HTMLElement | null = null

export type DialogSize = 'normal' | 'medium' | 'wide' | 'list'

export function createFrame(icon: string, size: DialogSize = 'normal'): DialogFrame {
  const root = cloneTemplate('t-dialog')
  setIcon(slot(root, 'icon'), icon)
  const dialog = root.querySelector('.ui-dialog')!
  dialog.classList.toggle('ui-dialog--medium', size === 'medium')
  dialog.classList.toggle('ui-dialog--wide', size === 'wide')
  dialog.classList.toggle('ui-dialog--list', size === 'list')
  return { root, title: slot(root, 'title'), sub: slot(root, 'sub'), body: slot(root, 'body'), foot: slot(root, 'foot') }
}

export function createNote(text: string): HTMLElement {
  const note = cloneTemplate('t-dialog-note')
  note.textContent = text
  return note
}

export function createButton(label: string, action: string, options: { primary?: boolean; danger?: boolean; icon?: string } = {}): HTMLButtonElement {
  const button = cloneTemplate('t-dialog-button') as HTMLButtonElement
  button.dataset.action = action
  button.classList.toggle('ui-button--primary', options.primary === true)
  button.classList.toggle('ui-button--secondary', options.primary !== true)
  button.classList.toggle('ui-button--danger', options.danger === true)
  button.querySelector('span')!.textContent = label
  const icon = button.querySelector<SVGElement>('.ui-icon')!
  icon.toggleAttribute('hidden', !options.icon)
  if (options.icon) setIcon(icon, options.icon)
  return button
}

export function showDialog(frame: DialogFrame): void {
  opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
  byId('dialog-host').replaceChildren(frame.root)
  const first = frame.root.querySelector<HTMLElement>('.ui-button--primary:not(:disabled), .ui-dialog__foot button')
  first?.focus()
}

export function hideDialog(): void {
  byId('dialog-host').replaceChildren()
  opener?.focus()
  opener = null
}

// Tab stays inside the open dialog.
export function trapFocus(event: KeyboardEvent, root: HTMLElement): void {
  const items = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)]
  if (items.length === 0) return
  const first = items[0]!
  const last = items[items.length - 1]!
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first.focus()
  } else if (!root.contains(document.activeElement)) {
    event.preventDefault()
    first.focus()
  }
}

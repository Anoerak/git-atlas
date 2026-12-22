import { stepBy, clampTo } from '../../core/settings/ranges.ts'
import type { Choice, Control } from '../../core/settings/catalog.ts'
import { cloneTemplate } from '../dom/template.ts'
import { state } from '../state/store.ts'

// One control of the settings panel. `set` shows a value and whether the row can be edited; edits go out through `onChange`.
export interface BoundControl {
  element: HTMLElement
  set(value: unknown, enabled: boolean): void
}

export type OnChange = (value: unknown) => void

function switchControl(onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-switch') as HTMLButtonElement
  element.addEventListener('click', () => onChange(element.getAttribute('aria-checked') !== 'true'))
  return {
    element,
    set(value, enabled) {
      element.setAttribute('aria-checked', String(value === true))
      element.disabled = !enabled
    },
  }
}

function numberControl(control: Extract<Control, { kind: 'number' }>, onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-number')
  const input = element.querySelector<HTMLInputElement>('.ui-number__input')!
  const unit = element.querySelector<HTMLElement>('.ui-number__unit')!
  const steps = [...element.querySelectorAll<HTMLButtonElement>('.ui-number__step')]
  let current = 0
  unit.hidden = !control.unit
  unit.textContent = control.unit ?? ''
  // A typed value is kept inside the limits; text that is not a number puts the old value back.
  const commit = () => {
    const typed = Number(input.value.trim())
    if (input.value.trim() === '' || !Number.isFinite(typed)) input.value = String(current)
    else if (clampTo(control.range, typed) !== current) onChange(clampTo(control.range, typed))
    else input.value = String(current)
  }
  input.addEventListener('change', commit)
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') input.blur()
    else if (event.key === 'Escape') {
      input.value = String(current)
      event.stopPropagation()
      input.blur()
    }
  })
  for (const button of steps) button.addEventListener('click', () => onChange(stepBy(control.range, current, button.dataset.step === '1' ? 1 : -1)))
  return {
    element,
    set(value, enabled) {
      current = typeof value === 'number' ? value : 0
      if (document.activeElement !== input) input.value = String(current)
      input.disabled = !enabled
      for (const button of steps) button.disabled = !enabled || (button.dataset.step === '1' ? current >= control.range.max : current <= control.range.min)
    },
  }
}

function segmentsControl(options: Choice[], onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-segments')
  const items = options.map((option) => {
    const item = cloneTemplate('t-set-choice') as HTMLButtonElement
    item.textContent = option.label
    item.addEventListener('click', () => onChange(option.value))
    return item
  })
  element.append(...items)
  return {
    element,
    set(value, enabled) {
      items.forEach((item, index) => {
        item.setAttribute('aria-checked', String(options[index]!.value === value))
        item.disabled = !enabled
      })
    },
  }
}

function chipsControl(options: Choice[], onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-chips')
  let current: string[] = []
  const chips = options.map((option) => {
    const chip = cloneTemplate('t-set-chip') as HTMLButtonElement
    chip.querySelector('span')!.textContent = option.label
    chip.addEventListener('click', () => onChange(current.includes(option.value) ? current.filter((item) => item !== option.value) : [...current, option.value]))
    return chip
  })
  element.append(...chips)
  return {
    element,
    set(value, enabled) {
      current = Array.isArray(value) ? (value as string[]) : []
      chips.forEach((chip, index) => {
        chip.setAttribute('aria-pressed', String(current.includes(options[index]!.value)))
        chip.disabled = !enabled
      })
    },
  }
}

// Names that can each be removed, and a button that asks for one more (the page opens the input box).
function tagsControl(control: Extract<Control, { kind: 'tags' }>, onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-tags')
  let current: string[] = []
  let editable = true
  const draw = () => {
    const tags = current.map((name) => {
      const tag = cloneTemplate('t-set-tag')
      const label = tag.querySelector<HTMLElement>('.ui-tag__name')!
      label.textContent = name
      tag.title = name
      const remove = tag.querySelector<HTMLButtonElement>('.ui-tag__remove')!
      remove.title = `Remove ${name}`
      remove.setAttribute('aria-label', `Remove ${name}`)
      remove.disabled = !editable
      remove.addEventListener('click', () => onChange(current.filter((item) => item !== name)))
      return tag
    })
    const add = cloneTemplate('t-set-tag-add') as HTMLButtonElement
    add.disabled = !editable
    add.addEventListener('click', () => onChange(null))
    const empty = document.createElement('span')
    empty.className = 'ui-tags__empty'
    empty.textContent = control.empty
    element.replaceChildren(...(current.length === 0 ? [empty] : tags), add)
  }
  return {
    element,
    set(value, enabled) {
      const next = Array.isArray(value) ? (value as string[]) : []
      if (next.join('\n') === current.join('\n') && enabled === editable && element.childElementCount > 0) return
      current = next
      editable = enabled
      draw()
    },
  }
}

// The repository to open with: its name, or "Last used", on a button that opens a quick pick.
function repoControl(onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-repo') as HTMLButtonElement
  const label = element.querySelector<HTMLElement>('.ui-select__label')!
  element.addEventListener('click', () => onChange(null))
  return {
    element,
    set(value, enabled) {
      label.textContent = typeof value === 'string' ? (state.repos.find((repo) => repo.id === value)?.name ?? value.split('/').pop() ?? value) : 'Last used'
      element.disabled = !enabled
    },
  }
}

// The Copilot model family, or "Automatic", on a button that opens a quick pick.
function modelControl(onChange: OnChange): BoundControl {
  const element = cloneTemplate('t-set-model') as HTMLButtonElement
  const label = element.querySelector<HTMLElement>('.ui-select__label')!
  element.addEventListener('click', () => onChange(null))
  return {
    element,
    set(value, enabled) {
      label.textContent = typeof value === 'string' && value !== '' ? value : 'Automatic'
      element.disabled = !enabled
    },
  }
}

export function createControl(control: Control, onChange: OnChange): BoundControl {
  if (control.kind === 'switch') return switchControl(onChange)
  if (control.kind === 'number') return numberControl(control, onChange)
  if (control.kind === 'segments') return segmentsControl(control.options, onChange)
  if (control.kind === 'chips') return chipsControl(control.options, onChange)
  if (control.kind === 'model') return modelControl(onChange)
  if (control.kind === 'tags') return tagsControl(control, onChange)
  return repoControl(onChange)
}

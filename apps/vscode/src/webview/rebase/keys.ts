import { hideDialog, trapFocus } from '../render/dialog-frame.ts'
import { actionForKey } from '../../core/rebase/actions.ts'
import { handleDirKey } from './dirs.ts'
import { moveTo } from './edit.ts'
import { cancelDrag } from './drag.ts'
import { moveSelection, setSelectedAction } from './actions.ts'
import { closePicker, openPicker, pickerOpen } from './picker.ts'
import { rb } from './store.ts'

const DIALOG = '#dialog-host .ui-dialog'

function openSelectedPicker(): void {
  const hash = rb.selected
  const button = hash ? document.querySelector<HTMLElement>(`.ui-rb-row[data-hash="${hash}"] .ui-rb-action`) : null
  if (hash && button) openPicker(hash, button)
}

// Moves the selected commit one row, for people who do not drag.
function moveSelected(step: -1 | 1): void {
  const { plan, selected } = rb
  if (!plan || !selected || plan.actions[selected] === undefined) return
  const at = plan.order.indexOf(selected)
  moveTo(selected, step < 0 ? (plan.order[at - 1] ?? selected) : (plan.order[at + 2] ?? null))
}

export function installKeys(): void {
  document.addEventListener('keydown', (event) => {
    const dialog = document.querySelector<HTMLElement>(DIALOG)
    if (event.key === 'Escape') {
      cancelDrag()
      if (pickerOpen()) closePicker()
      else if (dialog && !rb.running) hideDialog()
      return
    }
    if (dialog) {
      if (event.key === 'Tab') trapFocus(event, dialog.closest<HTMLElement>('.ui-scrim')!)
      return
    }
    if ((event.target as Element).closest('input, textarea') || event.metaKey || event.ctrlKey) return
    const dirRow = (event.target as Element).closest<HTMLElement>('.ui-rb-file--dir')
    if (dirRow && handleDirKey(event, dirRow)) return
    if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
      event.preventDefault()
      const step = event.key === 'ArrowUp' ? -1 : 1
      if (event.altKey) moveSelected(step)
      else moveSelection(step)
    } else if (event.key === 'Enter' && !(event.target as Element).closest('button')) {
      openSelectedPicker()
    } else if (actionForKey(event.key) && !event.altKey) {
      setSelectedAction(event.key)
      closePicker()
    }
  })
}

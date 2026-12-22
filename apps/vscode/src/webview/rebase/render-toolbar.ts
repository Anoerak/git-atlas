import { byId, slot } from '../dom/template.ts'
import { shortLabel } from './render-bottom.ts'
import { isPlanEdited } from './edit.ts'
import { rb } from './store.ts'

const SHORT = 7

export function renderToolbar(): void {
  const app = byId('rb-app')
  const { source, autoSquash } = rb
  slot(app, 'branch').textContent = source?.branch ?? ''
  slot(app, 'onto').textContent = shortLabel(rb.onto)
  slot(app, 'onto-hash').textContent = source && source.base.hash ? source.base.hash.slice(0, SHORT) : ''
  slot(app, 'caption-onto').textContent = shortLabel(rb.onto)
  const legend = slot(app, 'legend')
  const pushed = source?.upstream ?? null
  legend.hidden = pushed === null
  const note = pushed ? `Already on ${pushed}: changing these needs a force push` : ''
  slot(legend, 'legend-text').textContent = note
  legend.title = note
  const toggle = slot<HTMLButtonElement>(app, 'autosquash')
  toggle.setAttribute('aria-checked', String(autoSquash))
  const edited = isPlanEdited()
  toggle.disabled = edited
  toggle.title = edited ? 'Reset the plan to change this' : 'Moves fixup! and squash! commits next to the commit they fix'
}

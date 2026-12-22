import { prAction } from '../app/pr-flow.ts'
import { reloadPrPage } from '../app/pr-page-flow.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { button } from './pr-widgets.ts'

// A line that says why a part of the page is missing, with what the user can do about it.
export function noteBox(text: string): HTMLElement {
  const note = cloneTemplate('t-prp-note')
  slot(note, 'text').textContent = text
  const actions = slot(note, 'actions')
  if (/sign.?in/i.test(text)) actions.append(button('Sign in', 'user', () => void prAction({ kind: 'signIn' })))
  actions.append(button('Try again', 'sync', () => reloadPrPage()))
  return note
}

export function loadingBox(what: string): HTMLElement {
  const element = document.createElement('div')
  element.className = 'ui-prp__loading'
  element.textContent = `Loading ${what} from GitHub…`
  return element
}

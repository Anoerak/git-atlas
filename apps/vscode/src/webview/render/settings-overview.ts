import { prAction } from '../app/pr-flow.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'

// At the top of the settings: PR Overview is installed too (so everything would show twice) or left settings to import.
export function overviewNotice(): HTMLElement | null {
  const { installed, importable } = state.pr.overview
  if (!installed && !importable) return null
  const element = cloneTemplate('t-set-overview')
  slot(element, 'title').textContent = installed ? 'PR Overview is also installed' : 'Settings from PR Overview found'
  slot(element, 'text').textContent = installed
    ? 'Both extensions read the same pull requests, so you get two badges, two bells and two sets of alerts. Import its settings once, then uninstall it.'
    : 'You can bring them over once. They are copied only where Git Atlas has no value of its own.'
  slot(element, 'import').hidden = !importable
  slot(element, 'remove').hidden = !installed
  slot(element, 'import').addEventListener('click', () => void prAction({ kind: 'importOverview' }))
  slot(element, 'remove').addEventListener('click', () => void prAction({ kind: 'removeOverview' }))
  return element
}

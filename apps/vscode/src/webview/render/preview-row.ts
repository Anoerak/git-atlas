import { cloneTemplate, setIcon } from '../dom/template.ts'

export type Tone = 'warn' | 'ok' | ''

// One line of a dialog's preview box: an icon, a sentence and a small note on the right.
export function previewRow(icon: string, tone: Tone, text: string, note = '', mono = false): HTMLElement {
  const element = cloneTemplate('t-preview-row')
  const svg = element.querySelector('.ui-icon')!
  setIcon(svg, icon)
  svg.classList.toggle('is-warn', tone === 'warn')
  svg.classList.toggle('is-ok', tone === 'ok')
  const label = element.querySelector<HTMLElement>('.ui-preview__text')!
  label.textContent = text
  label.classList.toggle('ui-preview__text--mono', mono)
  const small = element.querySelector<HTMLElement>('.ui-preview__note')!
  small.textContent = note
  small.hidden = note === ''
  return element
}

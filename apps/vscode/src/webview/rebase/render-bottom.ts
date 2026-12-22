import { planSteps, summarize, validate } from '../../core/rebase/groups.ts'
import { headline, summaryTags } from '../../core/rebase/text.ts'
import { byId, setIcon, slot } from '../dom/template.ts'
import { isPlanEdited } from './edit.ts'
import { rb } from './store.ts'

const SHORT = 7
const HASH = /^[0-9a-f]{40}$/

export const shortLabel = (label: string): string => (HASH.test(label) ? label.slice(0, SHORT) : label)

function tagElement(icon: string, tone: string, text: string): HTMLElement {
  const tag = document.createElement('span')
  tag.className = `ui-rb-tag ui-rb-tag--${tone}`
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('class', 'ui-icon')
  svg.innerHTML = '<use href="#i-check"/>'
  setIcon(svg, icon)
  tag.append(svg, text)
  return tag
}

export function pushedCount(): number {
  if (!rb.plan) return 0
  return rb.plan.order.filter((hash) => rb.index.get(hash)?.pushed && rb.plan?.actions[hash] !== undefined).length
}

// The reason Start is not offered, or null.
export function blocker(): string | null {
  if (!rb.plan) return 'The commits are still loading.'
  if (rb.running) return 'The rebase is starting.'
  return validate(rb.plan, rb.index)
}

export function renderBottom(): void {
  const { plan, source, index, check, checking } = rb
  const summary = byId('rb-summary')
  if (!plan || !source) {
    summary.replaceChildren()
    return
  }
  const edited = isPlanEdited()
  const sums = summarize(plan, index)
  const head = document.createElement('b')
  head.textContent = headline(sums)
  const tags = summaryTags({ summary: sums, check, checking, steps: planSteps(plan, index), index, pushed: pushedCount(), upstream: source.upstream, edited })
  summary.replaceChildren(head, ...tags.map((tag) => tagElement(tag.icon, tag.tone, tag.text)))

  const main = byId('rb-main')
  slot<HTMLButtonElement>(main, 'reset').hidden = !edited
  slot<HTMLButtonElement>(byId('rb-app'), 'reset-top').disabled = !edited
  const start = slot<HTMLButtonElement>(main, 'start')
  const reason = blocker()
  start.disabled = reason !== null
  start.title = reason ?? ''
  slot(start, 'start-label').textContent = edited ? 'Start rebase' : `Rebase onto ${shortLabel(source.label)}`
}

import { relativeTime } from '../../core/format/time.ts'
import { shortName } from '../../core/format/name.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { BranchCardData } from '../../core/model/tree.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'

const BAR_MIN = 4
const BAR_PER_COMMIT = 6
const BAR_EMPTY = 2

function row(key: string, value: Node | string, note = ''): HTMLElement {
  const element = cloneTemplate('t-card-row')
  slot(element, 'key').textContent = key
  const target = slot(element, 'value')
  target.append(value)
  if (note) {
    const small = document.createElement('small')
    small.textContent = note
    target.append(small)
  }
  return element
}

function span(text: string, className: string): HTMLElement {
  const element = document.createElement('span')
  element.className = className
  element.textContent = text
  return element
}

function counts(ahead: number, behind: number, tail = ''): HTMLElement {
  const box = document.createElement('span')
  box.append(span(`↑${ahead}`, 'is-ahead'), ' ahead ', span(`↓${behind}`, 'is-behind'), ` behind${tail}`)
  return box
}

function mergeRow(data: BranchCardData): HTMLElement | null {
  if (data.merge === 'self' || data.merge === 'unknown' || !data.base) return null
  if (data.merge === 'merged') return row('Merge check', `Already merged into ${data.base}`)
  if (data.merge === 'clean') return row('Merge check', `Merges cleanly into ${data.base}`, 'git merge-tree, nothing is changed')
  const warn = document.createElement('span')
  warn.className = 'ui-card__warn'
  const icon = cloneTemplate('t-card-warn')
  warn.append(icon, `${data.conflicts.length} ${data.conflicts.length === 1 ? 'conflict' : 'conflicts'} in ${data.conflicts[0]}${data.conflicts.length > 1 ? ` and ${data.conflicts.length - 1} more` : ''}`)
  return row('Merge check', warn, 'git merge-tree, nothing is changed')
}

function activity(data: BranchCardData): HTMLElement {
  const bars = document.createElement('div')
  bars.className = 'ui-card__bars'
  bars.append(
    ...data.activity.map((count) => {
      const bar = document.createElement('i')
      bar.className = count > 0 ? '' : 'is-empty'
      bar.style.height = `${count > 0 ? BAR_MIN + count * BAR_PER_COMMIT : BAR_EMPTY}px`
      return bar
    }),
  )
  return bars
}

function localText(local: NonNullable<BranchCardData['local']>): string {
  const parts = [local.staged ? `${local.staged} staged` : '', local.changed ? `${local.changed} changed` : '', local.untracked ? `${local.untracked} untracked` : '', local.stashes ? `${local.stashes} ${local.stashes === 1 ? 'stash' : 'stashes'}` : '']
  return parts.filter(Boolean).join(' · ') || 'Clean'
}

// The hover card of a branch in the list: where it stands against its upstream and against the main branch.
export function createBranchCard(data: BranchCardData, now: number): HTMLElement {
  const card = cloneTemplate('t-card-branch')
  setIcon(slot(card, 'icon'), data.kind === 'remote' ? 'cloud' : 'branch')
  slot(card, 'name').textContent = data.name
  slot(card, 'current').hidden = !data.current
  slot(card, 'kind').textContent = data.kind === 'remote' ? 'Remote branch, as last fetched' : data.upstream ? `Local branch · tracks ${data.upstream.name}` : 'Local branch · not pushed'
  const rows: HTMLElement[] = [row('Last commit', data.subject, `${shortName(data.author)} · ${relativeTime(data.time, now)} · ${shortHash(data.hash)}`)]
  if (data.startedTime && data.base && data.baseAhead) rows.push(row('Started', `${relativeTime(data.startedTime, now)}, ${data.baseAhead} ${data.baseAhead === 1 ? 'commit' : 'commits'} after it left ${data.base}`))
  const { upstream } = data
  if (upstream?.gone) rows.push(row('Upstream', `${upstream.name} no longer exists on the remote`))
  else if (upstream) rows.push(row('Upstream', upstream.ahead === 0 && upstream.behind === 0 ? `In step with ${upstream.name}` : counts(upstream.ahead, upstream.behind, upstream.ahead > 0 && upstream.behind === 0 ? ' · not pushed yet' : '')))
  if (data.base && data.baseAhead !== null && data.baseBehind !== null) rows.push(row(`Against ${data.base}`, counts(data.baseAhead, data.baseBehind, ` ${data.base}`)))
  const merge = mergeRow(data)
  if (merge) rows.push(merge)
  if (data.local) rows.push(row('Local', localText(data.local)))
  rows.push(row('Activity', activity(data), `${data.activityTotal} ${data.activityTotal === 1 ? 'commit' : 'commits'} in the last 14 days`))
  slot(card, 'rows').replaceChildren(...rows)
  return card
}

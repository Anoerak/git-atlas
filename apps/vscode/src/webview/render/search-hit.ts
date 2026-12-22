import { shortName } from '../../core/format/name.ts'
import { matchRanges } from '../../core/format/highlight.ts'
import type { Range } from '../../core/format/highlight.ts'
import { rowTime } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { GraphRow } from '../../core/model/graph.ts'
import type { SearchHit, SearchQuery } from '../../core/model/search.ts'
import type { DateStyle } from '../../core/model/settings.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { setHighlighted } from '../dom/highlight.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import type { Mode } from '../state/app-state.ts'
import { createBadge } from './badge.ts'

export interface HitContext {
  query: SearchQuery | null
  // The graph row of the commit, undefined when it is older than the loaded part.
  row: GraphRow | undefined
  graphLoaded: boolean
  mode: Mode
  selected: boolean
  now: number
  dates: DateStyle
}

const BADGE_KINDS = new Set(['head', 'local', 'remote'])

function ranges(text: string, context: HitContext, ...modes: SearchQuery['mode'][]): Range[] {
  const { query } = context
  return query && modes.includes(query.mode) ? matchRanges(text, query) : []
}

function fillMatchLines(element: HTMLElement, hit: SearchHit, context: HitContext): void {
  const first = hit.matches[0]
  const file = slot(element, 'file')
  const code = slot(element, 'code')
  file.hidden = !first
  code.hidden = !first?.line
  if (first) {
    const more = hit.matches.length > 1 ? ` and ${hit.matches.length - 1} more` : ''
    setHighlighted(file, first.path, ranges(first.path, context, 'file'))
    if (more) file.append(more)
  }
  if (first?.line) {
    const sign = document.createElement('span')
    sign.className = `ui-hit__sign ${first.line.startsWith('+') ? 'is-add' : 'is-del'}`
    sign.textContent = first.line[0]!
    const text = document.createElement('span')
    const body = first.line.slice(1)
    setHighlighted(text, body, ranges(body, context, 'content'))
    code.replaceChildren(sign, text)
  }
  const snippet = slot(element, 'snippet')
  snippet.hidden = hit.snippet === null
  if (hit.snippet !== null) {
    setHighlighted(snippet, hit.snippet, ranges(hit.snippet, context, 'message'))
    snippet.prepend('…')
    snippet.append('…')
  }
}

function hashRanges(hash: string, context: HitContext): Range[] {
  const text = context.query?.mode === 'hash' ? context.query.text.toLowerCase() : ''
  return text !== '' && hash.startsWith(text) ? [[0, Math.min(text.length, shortHash(hash).length)]] : []
}

function fillMeta(element: HTMLElement, hit: SearchHit, context: HitContext): void {
  const who = shortName(hit.authorName)
  const whoRanges = ranges(who, context, 'author')
  const ago = rowTime(hit.authorTime, context.now, context.dates, context.mode === 'wide' ? 'short' : 'long')
  const short = shortHash(hit.hash)
  for (const name of ['avatar', 'avatar-sub']) fillAvatar(slot(element, name), hit.authorName, hit.avatar)
  for (const name of ['who', 'who-sub']) setHighlighted(slot(element, name), who, whoRanges)
  for (const name of ['hash', 'hash-sub']) setHighlighted(slot(element, name), short, hashRanges(hit.hash, context))
  for (const name of ['ago', 'ago-sub']) slot(element, name).textContent = ago
  const badge = context.row?.badges.find((item) => BADGE_KINDS.has(item.kind))
  slot(element, 'badge').replaceChildren(...(badge ? [createBadge(badge, context.row!.lane.color)] : []))
  slot(element, 'load').hidden = context.row !== undefined || !context.graphLoaded || context.mode !== 'sidebar'
}

export function createHit(hit: SearchHit, context: HitContext): HTMLElement {
  const element = cloneTemplate('t-hit')
  element.dataset.hash = hit.hash
  setHighlighted(slot(element, 'subject'), hit.subject, ranges(hit.subject, context, 'message'))
  fillMatchLines(element, hit, context)
  fillMeta(element, hit, context)
  syncHitSelection(element, context.selected)
  return element
}

export function syncHitSelection(element: HTMLElement, selected: boolean): void {
  element.classList.toggle('is-selected', selected)
  element.setAttribute('aria-selected', String(selected))
}

import { statusRows } from '../../core/pr/view/pull-status.ts'
import type { StatusRow } from '../../core/pr/view/pull-status.ts'
import { openRow } from '../app/pr-page-flow.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { ago } from './pr-page-facts.ts'
import { asideNodes } from './pr-page-aside.ts'
import { loadingBox, noteBox } from './pr-page-notes.ts'
import { timelineNodes } from './pr-page-timeline.ts'

const TONE_ICON: Record<StatusRow['tone'], string> = { ok: 'ok', bad: 'fail', wait: 'spinner', none: 'queued' }
const ROW_ICON: Record<string, string> = { review: 'eye', merge: 'merge' }

function cell(row: StatusRow): HTMLElement {
  const element = cloneTemplate('t-prp-cell')
  element.dataset.tone = row.tone
  setIcon(element.querySelector('.ui-prstrip__icon')!, row.id === 'checks' || row.tone !== 'wait' ? TONE_ICON[row.tone] : (ROW_ICON[row.id] ?? 'queued'))
  slot(element, 'title').textContent = row.title
  slot(element, 'sub').textContent = row.sub
  const preview = element.querySelector<HTMLElement>('[data-action="prp-preview"]')!
  preview.hidden = row.action !== 'preview-merge' || openRow()?.repoId === null || openRow() === undefined
  return element
}

function strip(rows: StatusRow[]): HTMLElement | null {
  if (rows.length === 0) return null
  const element = cloneTemplate('t-prp-strip')
  element.style.setProperty('--cells', String(rows.length))
  element.append(...rows.map(cell))
  return element
}

export function renderConversation(): void {
  const { data, loading } = state.prPage
  const detail = data?.detail ?? null
  const conversation = data?.conversation ?? null
  const view = cloneTemplate('t-prp-conversation')
  const main = slot(view, 'main')
  if (loading && !data) main.append(loadingBox('the conversation'))
  if (data?.conversationError) main.append(noteBox(`The conversation could not be read: ${data.conversationError}`))
  if (detail) {
    const rows = statusRows(detail, conversation ?? undefined, ago)
    const element = strip(rows)
    if (element) main.append(element)
  }
  if (conversation) main.append(...timelineNodes(conversation))
  slot(view, 'aside').append(...asideNodes(detail, conversation))
  // When both reads failed for the same reason, the note in the main column says it already.
  if (data?.detailError && !detail && data.detailError !== data.conversationError) slot(view, 'aside').append(noteBox(`Details could not be read: ${data.detailError}`))
  byId('prp-body').replaceChildren(view)
}

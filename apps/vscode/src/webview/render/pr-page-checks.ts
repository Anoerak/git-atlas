import { checkDuration, tallyChecks } from '../../core/pr/model/pull-detail.ts'
import type { CheckItem, CheckStatus } from '../../core/pr/model/pull-detail.ts'
import { prAction } from '../app/pr-flow.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { listRow } from './pr-widgets.ts'

const ICON: Record<CheckStatus, string> = { passed: 'ok', failed: 'fail', running: 'spinner', queued: 'queued' }
const TONE: Record<CheckStatus, string> = { passed: 'success', failed: 'failure', running: 'pending', queued: 'none' }
const WORD: Record<CheckStatus, string> = { passed: 'passed', failed: 'failed', running: 'running', queued: 'queued' }

// What failed comes first; the rest stay in the order GitHub lists them.
export const sortedChecks = (checks: readonly CheckItem[]): CheckItem[] => [...checks.filter((check) => check.status === 'failed'), ...checks.filter((check) => check.status !== 'failed')]

// "3 of 5 running", "1 failed", "All passed": what the heading of a list of checks says.
export function checksSummary(checks: readonly CheckItem[]): string {
  const tally = tallyChecks(checks)
  const pending = tally.running + tally.queued
  if (tally.failed > 0) return `${tally.failed} of ${checks.length} failed`
  if (pending > 0) return `${pending} of ${checks.length} running`
  return checks.length === 0 ? 'No checks' : 'All passed'
}

// A check as a line of the side column and of the details panel: its state, name and how long it took.
export function checkLine(check: CheckItem): HTMLElement {
  const duration = checkDuration(check, Date.now())
  const row = listRow(ICON[check.status], TONE[check.status], check.name, duration ?? (check.status === 'queued' ? 'queued' : ''))
  row.title = `${check.name}: ${WORD[check.status]}${check.url ? '. Click for the details on GitHub.' : ''}`
  if (check.url) {
    row.classList.add('is-link')
    const url = check.url
    row.addEventListener('click', () => void prAction({ kind: 'browser', url }))
  }
  return row
}

function checkRow(check: CheckItem): HTMLElement {
  const row = cloneTemplate('t-prp-check')
  const line = checkLine(check)
  row.querySelector('.ui-icon')!.replaceWith(line.querySelector('.ui-icon')!)
  row.dataset.tone = TONE[check.status]
  slot(row, 'name').textContent = check.name
  slot(row, 'kind').textContent = WORD[check.status]
  slot(row, 'time').textContent = checkDuration(check, Date.now()) ?? ''
  const open = slot(row, 'open')
  open.hidden = !check.url
  if (check.url) open.dataset.url = check.url
  return row
}

export function renderChecksTab(): void {
  const checks = state.prPage.data?.detail?.checks ?? []
  const view = cloneTemplate('t-prp-checks')
  slot(view, 'sum').textContent = checks.length === 0 ? 'This pull request has no checks.' : checksSummary(checks)
  slot(view, 'list').append(...sortedChecks(checks).map(checkRow))
  byId('prp-body').replaceChildren(view)
}

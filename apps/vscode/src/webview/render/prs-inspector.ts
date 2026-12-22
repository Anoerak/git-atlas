import { reviewText } from '../../core/pr/format/pr-view-text.ts'
import { inboxRowMenu } from '../../core/pr/view/inbox-menu.ts'
import { prRowMenu } from '../../core/pr/view/pr-menu.ts'
import type { InboxItem } from '../../core/pr/view/inbox-page.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { openPr, openThread, prAction, selectPr, selectThread } from '../app/pr-flow.ts'
import { openPrPage } from '../app/pr-page-flow.ts'
import { inspectorDetail } from './prs-inspector-detail.ts'
import { showInGraph } from '../app/pr-graph.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { checksDetail, conflicts, stateIcon, stateText } from './pr-format.ts'
import { findPrRow, findThread } from './prs-list.ts'
import { chip, button, fact, iconButton, moreMenu } from './pr-widgets.ts'
import { markDone, muteThread } from './thread-done.ts'

function forPr(row: PrRow): HTMLElement {
  const element = cloneTemplate('t-pr-inspector')
  const iconHost = element.querySelector<HTMLElement>('.ui-prins__state')!
  iconHost.className = `ui-prins__state ui-prstate--${row.state}`
  setIcon(iconHost.querySelector('.ui-icon')!, stateIcon(row))
  slot(element, 'title').textContent = row.title
  slot(element, 'meta').textContent = `${row.repo} #${row.number} by ${row.author}, opened ${row.openedAge} ago`
  slot(element, 'chips').append(
    chip(stateText(row)),
    chip(checksDetail(row), row.checks === 'failure' ? 'bad' : row.checks === 'success' ? 'good' : ''),
    ...(conflicts(row) ? [chip('Has conflicts', 'bad')] : []),
    ...row.labels.map((label) => chip(label, 'label')),
  )
  slot(element, 'facts').append(
    fact('Branch', row.isCrossRepository ? `${row.branch} (from a fork)` : row.branch),
    fact('Review', reviewText(row.review)),
    fact('Updated', `${row.age} ago`),
  )
  const local = row.repoId !== null
  slot(element, 'actions').append(
    button('Open conversation', 'comment', () => openPrPage(row.repo, row.number), { primary: true }),
    button('Show in graph', 'graph', () => void showInGraph(row.id), { disabled: !local, title: local ? '' : `${row.repo} is not open in VS Code` }),
    iconButton('external', 'Open on GitHub', () => openPr(row, true)),
    iconButton('dots', 'More', (event) => moreMenu(event, prRowMenu(row))),
  )
  slot(element, 'detail').replaceChildren(...inspectorDetail(row))
  return element
}

function forThread(item: InboxItem): HTMLElement {
  const element = cloneTemplate('t-pr-inspector')
  const iconHost = element.querySelector<HTMLElement>('.ui-prins__state')!
  setIcon(iconHost.querySelector('.ui-icon')!, item.kind === 'issue' ? 'issue' : item.kind === 'pr' ? 'pr' : 'bell')
  slot(element, 'title').textContent = item.title
  slot(element, 'meta').textContent = `${item.repo}${item.number === null ? '' : ` #${item.number}`}, ${item.typeText}`
  slot(element, 'chips').append(chip(item.reasonText), ...(item.unread ? [chip('Unread', 'good')] : []))
  slot(element, 'facts').append(fact('Updated', `${item.age} ago`), fact('Type', item.typeText))
  slot(element, 'actions').append(
    button('Open', 'comment', () => openThread(item.id), { primary: true }),
    ...(item.unread ? [button('Mark as read', 'eye', () => void prAction({ kind: 'markRead', id: item.id }))] : []),
    button('Done', 'check', () => void markDone(item.id)),
    iconButton('mute', 'Mute: stop GitHub notifying about this thread', () => void muteThread(item.id)),
    iconButton('dots', 'More', (event) => moreMenu(event, inboxRowMenu(item))),
  )
  return element
}

// The details of the selected row: a column on the right in an editor tab, a sheet at the foot of the side bar.
export function renderInspector(): void {
  const host = byId('prs-inspector')
  const id = state.page === 'inbox' ? state.inboxSelected : state.prSelected
  const found = id === null ? undefined : state.page === 'inbox' ? findThread(id) : findPrRow(id)
  host.hidden = found === undefined
  host.dataset.open = String(found !== undefined)
  if (!found) return host.replaceChildren()
  const node = state.page === 'inbox' ? forThread(found as InboxItem) : forPr(found as PrRow)
  node.querySelector('[data-action="prs-close"]')?.addEventListener('click', () => (state.page === 'inbox' ? selectThread(null) : selectPr(null)))
  host.replaceChildren(node)
}

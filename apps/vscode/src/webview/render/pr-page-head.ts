import type { MenuItem } from '../../core/menu/types.ts'
import { openRow, reloadPrPage, setPrTab } from '../app/pr-page-flow.ts'
import { prAction } from '../app/pr-flow.ts'
import { toggleSettings } from '../app/settings.ts'
import { showInGraph } from '../app/pr-graph.ts'
import { fillAvatarUrl } from '../dom/avatar.ts'
import { request } from '../rpc.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import type { PrTab } from '../state/pr-page-state.ts'
import { state } from '../state/store.ts'
import { button, iconButton, moreMenu } from './pr-widgets.ts'
import { ago, pageFacts } from './pr-page-facts.ts'
import type { PageFacts } from './pr-page-facts.ts'

const PILL: Record<string, string> = { open: 'Open', draft: 'Draft', merged: 'Merged', closed: 'Closed' }
const STATE_ICON: Record<string, string> = { open: 'pr', draft: 'pr-draft', merged: 'merged', closed: 'pr' }

function code(text: string): HTMLElement {
  const element = document.createElement('code')
  element.className = 'ui-prp__ref'
  element.textContent = text
  return element
}

function subLine(facts: PageFacts): Node[] {
  const commits = facts.commits === null ? '' : ` ${facts.commits} ${facts.commits === 1 ? 'commit' : 'commits'}`
  const opened = ago(facts.createdAt)
  return [
    Object.assign(document.createElement('b'), { textContent: facts.author }),
    document.createTextNode(` wants to merge${commits} into `),
    code(facts.base || '…'),
    document.createTextNode(' from '),
    code(facts.branch),
    document.createTextNode(opened ? ` · opened ${opened}` : ''),
  ]
}

function tab(id: PrTab, label: string, icon: string, count: number | null): HTMLElement {
  const element = cloneTemplate('t-prp-tab')
  setIcon(element.querySelector('.ui-icon')!, icon)
  element.querySelector('span')!.textContent = label
  element.dataset.tab = id
  const active = state.prOpen?.tab === id
  element.setAttribute('aria-selected', String(active))
  element.classList.toggle('is-active', active)
  const badge = element.querySelector<HTMLElement>('i')!
  badge.hidden = count === null
  badge.textContent = count === null ? '' : String(count)
  return element
}

export function renderHead(): void {
  const facts = pageFacts()
  const host = byId('prp-head')
  if (!facts) return host.replaceChildren()
  const head = cloneTemplate('t-prp-head')
  const icon = slot(head, 'state')
  icon.className = `ui-prins__state ui-prstate--${facts.state}`
  setIcon(icon.querySelector('.ui-icon')!, STATE_ICON[facts.state] ?? 'pr')
  slot(head, 'title').textContent = facts.title
  slot(head, 'number').textContent = `#${facts.number}`
  const pill = slot(head, 'pill')
  pill.textContent = PILL[facts.state] ?? ''
  pill.dataset.state = facts.state
  fillAvatarUrl(slot(head, 'avatar'), facts.author, facts.avatarUrl)
  slot(head, 'sub').replaceChildren(...subLine(facts))
  const data = state.prPage.data
  const checks = data?.detail?.checks.length ?? null
  slot(head, 'tabs').append(
    tab('conversation', 'Conversation', 'comment', null),
    tab('files', 'Files changed', 'file', data?.detail?.changedFiles ?? null),
    tab('checks', 'Checks', 'ok', checks === 0 ? null : checks),
  )
  host.replaceChildren(head)
}

function sourceMenu(url: string): MenuItem[] {
  return [
    { label: 'Open on GitHub', command: { type: 'pr-run', action: { kind: 'browser', url } } },
    { label: 'Copy link', command: { type: 'copy', text: url } },
  ]
}

export function renderBar(): void {
  const facts = pageFacts()
  const host = byId('prp-bar')
  if (!facts) return host.replaceChildren()
  const bar = cloneTemplate('t-prp-bar')
  slot(bar, 'repo').textContent = facts.repo
  slot(bar, 'number').textContent = `#${facts.number}`
  const row = openRow()
  const local = row?.repoId !== null && row !== undefined
  const fork = row?.isCrossRepository === true
  // Why a button that needs the repository here is greyed out, or what it does.
  const why = (action: string): string => (!local ? `${facts.repo} is not open in VS Code` : fork ? 'This branch lives in a fork' : action)
  slot(bar, 'actions').append(
    button('Show in graph', 'graph', () => row && void showInGraph(row.id), { disabled: !local || fork, title: why('Show this branch in the graph') }),
    button('Check out', 'branch', () => row && void prAction({ kind: 'checkout', repo: row.repo, branch: row.branch, fork: row.isCrossRepository }), { disabled: !local || fork, title: why('Check out this branch') }),
    button('Open on GitHub', 'external', () => void prAction({ kind: 'browser', url: facts.url }), { disabled: facts.url === '', title: 'Open this pull request on GitHub' }),
    iconButton('dots', 'More', (event) => moreMenu(event, sourceMenu(facts.url))),
    iconButton('sync', 'Reload from GitHub', () => reloadPrPage()),
    ...(state.mode === 'sidebar' ? [iconButton('expand', 'Open Git Atlas in an editor tab', () => void request('command', { name: 'openInEditor' }))] : []),
    iconButton('gear', 'Settings', () => toggleSettings()),
  )
  host.replaceChildren(bar)
}

export const showTab = (tab: PrTab): void => setPrTab(tab)

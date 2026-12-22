import { badgeMenu } from '../../core/menu/badge-menu.ts'
import type { MenuItem } from '../../core/menu/types.ts'
import type { Pin } from '../../core/model/pin.ts'
import type { RefBadge, RefRecord, StashRecord } from '../../core/model/ref.ts'
import { branchCard } from '../app/cards.ts'
import { perform } from '../app/perform.ts'
import { isBranchVisible, toggleBranchVisibility, toggleRefs } from '../app/prefs.ts'
import { runMenuCommand } from '../app/menu-commands.ts'
import { revealCommit } from '../app/reveal.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { createBranchCard } from './branch-card.ts'
import { showMenu } from './context-menu.ts'
import { clearFloating, placeFloating } from './floating.ts'
import { menuContext } from './graph-menu.ts'
import { selectRowByHash } from './graph-list.ts'
import { createSection, iconButton } from './section.ts'

interface NavEntry {
  icon: string
  label: string
  title: string
  meta: Node | string
  hash: string
  badge: RefBadge | null
  current: boolean
  nested: boolean
  // Branch name for the show/hide eye, null when the entry has none.
  toggleName: string | null
}

function metaFor(ref: RefRecord): Node | string {
  const meta = document.createDocumentFragment()
  const part = (text: string, className: string) => {
    const span = document.createElement('span')
    span.className = className
    span.textContent = text
    meta.append(span)
  }
  if (ref.ahead > 0) part(`↑${ref.ahead}`, 'is-ahead')
  if (ref.behind > 0) part(`↓${ref.behind}`, 'is-behind')
  if (ref.merged) part('merged', '')
  return meta
}

function entryFor(ref: RefRecord, nested: boolean): NavEntry {
  const kind = ref.kind === 'remote' ? 'remote' : ref.current ? 'head' : 'local'
  const icon = ref.kind === 'remote' ? 'cloud' : ref.kind === 'tag' ? 'tag' : 'branch'
  const badge: RefBadge = ref.kind === 'tag' ? { label: ref.name, kind: 'tag', both: false, remote: null } : { label: ref.name, kind, both: false, remote: ref.remote }
  const label = nested && ref.remote ? ref.name.slice(ref.remote.length + 1) : ref.name
  return { icon, label, title: ref.name, meta: ref.kind === 'branch' ? metaFor(ref) : '', hash: ref.hash, badge, current: ref.current, nested, toggleName: ref.kind === 'tag' ? null : ref.name }
}

function stashEntry(stash: StashRecord): NavEntry {
  const badge: RefBadge = { label: stash.ref, kind: 'stash', both: false, remote: null }
  const label = stash.message.replace(/^(WIP )?on [^:]+: /i, '')
  return { icon: 'stash', label, title: stash.ref, meta: stash.ref, hash: stash.base, badge, current: false, nested: false, toggleName: null }
}

const CARD_SELECTOR = '.ui-card--branch'
let cardTimer: ReturnType<typeof setTimeout> | undefined

function hideBranchCard(): void {
  clearTimeout(cardTimer)
  clearFloating(CARD_SELECTOR)
}

// The hover card of a branch: what the host works out about it, shown beside the list after the pointer has rested.
function watchBranchCard(item: HTMLElement, name: string): void {
  item.addEventListener('mouseenter', () => {
    if (!state.settings.hoverCards) return
    clearTimeout(cardTimer)
    cardTimer = setTimeout(() => {
      void branchCard(name)
        .then((data) => {
          if (item.matches(':hover')) placeFloating(createBranchCard(data, Date.now()), item.getBoundingClientRect(), 0, 'right')
        })
        .catch(() => undefined)
    }, state.settings.hoverDelay)
  })
  item.addEventListener('mouseleave', hideBranchCard)
  item.addEventListener('mousedown', hideBranchCard)
}

function createItem(entry: NavEntry): HTMLElement {
  const item = cloneTemplate('t-nav-item')
  setIcon(item.querySelector('.ui-icon')!, entry.icon)
  item.querySelector('.ui-nav-item__label')!.textContent = entry.label
  item.querySelector('.ui-nav-item__meta')!.append(entry.meta)
  item.classList.toggle('is-current', entry.current)
  item.classList.toggle('ui-nav-item--nested', entry.nested)
  // A branch with a hover card needs no tooltip over it: the card names it in full.
  const withCard = entry.badge !== null && entry.badge !== undefined && (entry.badge.kind === 'head' || entry.badge.kind === 'local' || entry.badge.kind === 'remote')
  if (!(withCard && state.settings.hoverCards)) item.title = entry.title
  const eye = item.querySelector<HTMLElement>('.ui-nav-item__eye')!
  if (entry.toggleName === null) eye.remove()
  else {
    const name = entry.toggleName
    item.classList.toggle('is-hidden', !isBranchVisible(name))
    eye.addEventListener('click', (event) => {
      event.stopPropagation()
      toggleBranchVisibility(name)
    })
  }
  item.addEventListener('click', () => selectRowByHash(entry.hash))
  if (withCard) watchBranchCard(item, entry.title)
  item.addEventListener('contextmenu', (event) => {
    if (!entry.badge) return
    event.preventDefault()
    showMenu(badgeMenu(entry.badge, menuContext()), event.clientX, event.clientY, runMenuCommand)
  })
  return item
}

function section(id: string, title: string, entries: NavEntry[], tools: HTMLElement[] = []): Node[] {
  return createSection({ id: `nav:${id}`, title, count: entries.length, tools, body: entries.map(createItem), template: 't-nav-section' }).nodes
}

function remoteGroups(remotes: RefRecord[], names: string[]): Node[] {
  const body = names.flatMap((name) => {
    const group = document.createElement('div')
    const title = cloneTemplate('t-nav-item')
    title.classList.add('ui-nav-item--group')
    setIcon(title.querySelector('.ui-icon')!, 'cloud')
    title.querySelector('.ui-nav-item__label')!.textContent = name
    title.querySelector('.ui-nav-item__eye')!.remove()
    group.append(title, ...remotes.filter((ref) => ref.remote === name).map((ref) => createItem(entryFor(ref, true))))
    return group
  })
  return createSection({ id: 'nav:remotes', title: 'Remotes', count: names.length, body, template: 't-nav-section' }).nodes
}

function pinItem(pin: Pin): HTMLElement {
  const item = cloneTemplate('t-pin-item')
  slot(item, 'subject').textContent = pin.subject
  slot(item, 'note').textContent = pin.note
  slot(item, 'note').hidden = pin.note === ''
  item.title = pin.note ? `${pin.subject}\n${pin.note}` : pin.subject
  item.classList.toggle('is-current', pin.hash === state.selected)
  item.addEventListener('click', () => void revealCommit(pin.hash))
  item.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    const items: MenuItem[] = [{ label: 'Unpin commit', command: { type: 'pin', hash: pin.hash, pinned: false } }]
    showMenu(items, event.clientX, event.clientY, runMenuCommand)
  })
  return item
}

function pinned(): Node[] {
  if (state.pins.length === 0) return []
  return createSection({ id: 'nav:pinned', title: 'Pinned', count: state.pins.length, body: state.pins.map(pinItem), template: 't-nav-section' }).nodes
}

export function initRefsNav(): void {
  const host = byId('refs-host')
  const render = () => {
    const refs = state.refs
    if (!refs || state.mode !== 'wide') {
      host.replaceChildren()
      return
    }
    const newBranch = iconButton('plus', 'New branch from HEAD', () => void perform({ kind: 'createBranch', from: 'HEAD' }))
    const hide = iconButton('sidebar', 'Hide the branch list', toggleRefs)
    const branches = [...refs.branches].sort((a, b) => Number(b.current) - Number(a.current))
    hideBranchCard()
    host.replaceChildren(
      ...pinned(),
      ...section('branches', 'Branches', branches.map((ref) => entryFor(ref, false)), [newBranch, hide]),
      ...remoteGroups(refs.remotes, refs.remoteNames),
      ...section('tags', 'Tags', refs.tags.map((ref) => entryFor(ref, false))),
      ...section('stashes', 'Stashes', refs.stashes.map(stashEntry)),
    )
  }
  watch(['refs', 'mode', 'prefs', 'pins', 'selected', 'settings'], render)
  render()
}

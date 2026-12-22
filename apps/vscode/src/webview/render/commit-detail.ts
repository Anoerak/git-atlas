import { absoluteTime, relativeTime } from '../../core/format/time.ts'
import { totalLines } from '../../core/git/parse-diff.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { GraphRow } from '../../core/model/graph.ts'
import type { FileChange } from '../../core/model/status.ts'
import { handleDirClick } from '../app/dirs.ts'
import { openDiff } from '../app/open-diff.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { byId, cloneFragment, cloneTemplate, setText, slot } from '../dom/template.ts'
import { state, update, watch } from '../state/store.ts'
import { prOfBadges } from '../app/branch-prs.ts'
import { createBadge } from './badge.ts'
import { createPrCard } from './pr-card.ts'
import { renderFileList } from './file-list.ts'
import { foldButton } from './file-view-tools.ts'

const MINUS = '−'

function selectedRow(): GraphRow | undefined {
  return state.graph?.rows.find((row) => row.hash === state.selected)
}

// While searching, the files that made the selected commit match carry a chip.
function flagMatches(list: HTMLElement, files: FileChange[]): void {
  const hit = state.search.open ? state.search.result?.hits.find((item) => item.hash === state.selected) : undefined
  const paths = new Set(hit?.matches.map((match) => match.path))
  if (paths.size === 0) return
  for (const row of list.querySelectorAll<HTMLElement>('[data-index]')) {
    if (!paths.has(files[Number(row.dataset.index)]?.path ?? '')) continue
    const chip = document.createElement('span')
    chip.className = 'ui-file__match'
    chip.textContent = 'match'
    row.querySelector('.ui-file__dir')!.after(chip)
  }
}

function renderFiles(host: HTMLElement): void {
  const view = state.commit
  const list = slot(host, 'files')
  if (!view) {
    list.replaceChildren()
    return
  }
  const hash = view.detail.hash
  const keyOf = (file: { path: string }) => `commit:${hash}:${file.path}`
  renderFileList(list, { files: view.files, view: state.prefs.fileView, selectedKey: state.selectedFile, keyOf, actions: [], withBar: false, scope: 'commit', folded: new Set(state.collapsedDirs) })
  flagMatches(list, view.files)
  list.onclick = (event) => {
    if (handleDirClick(event)) return
    const row = (event.target as Element).closest<HTMLElement>('[data-index]')
    const file = row ? view.files[Number(row.dataset.index)] : undefined
    if (!file) return
    update({ selectedFile: keyOf(file) })
    openDiff({ type: 'commit', hash, parent: view.detail.parents[0] ?? null, file })
  }
}

function renderHead(host: HTMLElement): void {
  const view = state.commit
  const wide = state.mode === 'wide'
  const totals = totalLines(view?.files ?? [])
  const count = view?.files.length ?? 0
  setText(host, 'count', view ? `${count} ${count === 1 ? 'file' : 'files'}${wide ? ' changed' : ''}` : '')
  setText(host, 'add', view ? `+${totals.additions}` : '')
  setText(host, 'del', view ? `${MINUS}${totals.deletions}` : '')
  for (const button of host.querySelectorAll<HTMLElement>('[data-action="file-view"]')) button.classList.toggle('is-active', button.dataset.mode === state.prefs.fileView)
  // The fold button only exists while the files are a tree.
  slot(host, 'fold').replaceChildren(...(view && state.prefs.fileView === 'tree' ? [foldButton([{ scope: 'commit', files: view.files }])] : []))
}

// A pinned commit shows its note above the message.
function renderPin(host: HTMLElement): void {
  const pin = state.pins.find((item) => item.hash === state.selected)
  const strip = pin ? cloneTemplate('t-pin-strip') : null
  if (strip && pin) slot(strip, 'note').textContent = pin.note || 'No note'
  slot(host, 'pin').replaceChildren(...(strip ? [strip] : []))
}

// The pull request of the branch this commit is the tip of, if one is open.
function renderPr(host: HTMLElement): void {
  const row = selectedRow()
  const found = row && !row.wip ? prOfBadges(row.badges) : undefined
  slot(host, 'pr').replaceChildren(...(found ? [createPrCard(found)] : []))
}

function renderBody(host: HTMLElement): void {
  const detail = state.commit?.detail
  const row = selectedRow()
  const wide = state.mode === 'wide'
  slot(host, 'badges').replaceChildren(...(row && detail ? row.badges.map((badge) => createBadge(badge, row.lane.color)) : []))
  setText(host, 'subject', detail?.subject ?? (state.selected ? '' : 'Select a commit'))
  setText(host, 'message', detail?.body ?? '')
  const who = detail?.authorName ?? ''
  setText(host, 'who', who)
  fillAvatar(slot(host, 'avatar'), who, state.commit?.authorAvatar ?? '')
  const ago = detail ? relativeTime(detail.authorTime, Date.now()) : ''
  setText(host, 'when', detail && wide ? `${absoluteTime(detail.authorTime)} · ${ago}` : ago)
  setText(host, 'hash', detail ? shortHash(detail.hash) : '')
  const parent = slot(host, 'parent')
  parent.hidden = !detail || detail.parents.length === 0
  parent.dataset.hash = detail?.parents[0] ?? ''
  parent.title = detail?.parents.map(shortHash).join(', ') ?? ''
  setText(host, 'parent-hash', detail?.parents[0] ? shortHash(detail.parents[0]) : '')
}

export function initDetail(): void {
  const host = byId('detail-host')
  host.append(cloneFragment('t-detail'))
  const render = () => {
    renderPin(host)
    renderPr(host)
    renderBody(host)
    renderHead(host)
    renderFiles(host)
  }
  watch(['selected', 'commit', 'graph', 'mode', 'prefs', 'collapsedDirs', 'selectedFile', 'avatarBase', 'search', 'pins', 'pr'], render)
  render()
}

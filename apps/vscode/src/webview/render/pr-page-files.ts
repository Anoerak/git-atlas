import type { FilePatch } from '../../core/pr/github/fetch-pull-detail.ts'
import type { ChangedFile } from '../../core/pr/model/pull-detail.ts'
import type { FileChange } from '../../core/model/status.ts'
import { threadsByPath } from '../../core/pr/view/pull-timeline.ts'
import { defaultFile, selectPrFile } from '../app/pr-page-flow.ts'
import { handleDirClick } from '../app/dirs.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { renderFileList } from './file-list.ts'
import { viewTools } from './file-view-tools.ts'
import { diffHead, diffNodes } from './pr-page-diff.ts'
import { loadingBox, noteBox } from './pr-page-notes.ts'

const SCOPE = 'prpage'

const asChange = (file: ChangedFile): FileChange => ({ path: file.path, oldPath: null, status: file.status, additions: file.additions, deletions: file.deletions })

// The tree comes from the details, which arrive at once; the diffs come from a second read. Either one can stand in for the other.
function filesOf(): FileChange[] {
  const { data, patches } = state.prPage
  if (data?.detail) return data.detail.files.map(asChange)
  return (patches?.files ?? []).map(asChange)
}

function badgeThreads(list: HTMLElement, files: FileChange[]): void {
  const threads = threadsByPath(state.prPage.data?.conversation?.threads ?? [])
  for (const row of list.querySelectorAll<HTMLElement>('.ui-file[data-index]')) {
    const count = threads.get(files[Number(row.dataset.index)]?.path ?? '')?.length ?? 0
    if (count === 0) continue
    const badge = document.createElement('span')
    badge.className = 'ui-file__threads'
    badge.title = `${count} review ${count === 1 ? 'thread' : 'threads'}`
    const icon = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
    icon.setAttribute('class', 'ui-icon')
    icon.innerHTML = '<use href="#i-comment"/>'
    badge.append(icon, String(count))
    row.querySelector('.ui-file__name')?.after(badge)
  }
}

function diffPane(pane: HTMLElement, selected: string | null): void {
  const { patches, patchesLoading, diff } = state.prPage
  if (patchesLoading || (patches === null && !state.prPage.data)) return pane.replaceChildren(loadingBox('the diffs'))
  if (patches?.error) return pane.replaceChildren(noteBox(`The diffs could not be read: ${patches.error}`))
  const shown: FilePatch | undefined = patches?.files.find((item) => item.path === selected) ?? patches?.files[0]
  if (!shown) return pane.replaceChildren(loadingBox('the diffs'))
  const threads = threadsByPath(state.prPage.data?.conversation?.threads ?? []).get(shown.path) ?? []
  pane.replaceChildren(diffHead(shown, diff), ...diffNodes(shown, diff, threads))
  pane.scrollTop = 0
}

export function renderFilesTab(): void {
  // The page is drawn again when a file is picked; the tree keeps its place.
  const treeScroll = byId('prp-body').querySelector<HTMLElement>('.ui-prf__list')?.scrollTop ?? 0
  const files = filesOf()
  const view = cloneTemplate('t-prp-files')
  const detail = state.prPage.data?.detail
  const total = detail ? `${detail.changedFiles} files` : `${files.length} files`
  slot(view, 'total').textContent = total
  if (detail) {
    for (const [text, tone] of [[`+${detail.additions}`, 'is-add'], [`−${detail.deletions}`, 'is-del']] as const) slot(view, 'total').append(' ', Object.assign(document.createElement('span'), { className: tone, textContent: text }))
  }
  slot(view, 'tools').append(...viewTools([{ scope: SCOPE, files }]))
  const selected = state.prPage.file ?? defaultFile(state.prPage.patches?.files.map((item) => item.path) ?? [])
  const list = slot(view, 'list')
  if (state.prPage.loading && files.length === 0) list.append(loadingBox('the files'))
  else if (files.length === 0 && state.prPage.data?.detailError) list.append(noteBox(state.prPage.data.detailError))
  else {
    renderFileList(list, { files, view: state.prefs.fileView, selectedKey: selected, keyOf: (file) => file.path, actions: [], withBar: false, scope: SCOPE, folded: new Set(state.collapsedDirs) })
    badgeThreads(list, files)
  }
  list.addEventListener('click', (event) => {
    if (handleDirClick(event)) return
    const row = (event.target as Element).closest<HTMLElement>('.ui-file[data-index]')
    const path = row ? files[Number(row.dataset.index)]?.path : undefined
    if (path) selectPrFile(path)
  })
  diffPane(slot(view, 'diff'), selected)
  byId('prp-body').replaceChildren(view)
  list.scrollTop = treeScroll
}

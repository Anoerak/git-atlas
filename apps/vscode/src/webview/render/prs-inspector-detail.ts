import type { FileChange } from '../../core/model/status.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { handleDirClick } from '../app/dirs.ts'
import { openPrPage, selectPrFile } from '../app/pr-page-flow.ts'
import { prKey } from '../state/pr-page-state.ts'
import { state } from '../state/store.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { renderFileList } from './file-list.ts'
import { viewTools } from './file-view-tools.ts'
import { checkLine, checksSummary, sortedChecks } from './pr-page-checks.ts'
import { reviewerRow } from './pr-page-people.ts'
import { chip } from './pr-widgets.ts'
import { loadingBox } from './pr-page-notes.ts'

const SCOPE = 'prins'

function section(title: string, tail: string, body: Node[]): HTMLElement {
  const element = cloneTemplate('t-prp-aside-section')
  slot(element, 'title').textContent = title
  slot(element, 'tail').textContent = tail
  slot(element, 'body').append(...body)
  return element
}

// Only the details of the selected row count: a late answer for another one is not drawn.
function current(row: PrRow) {
  const detail = state.prDetail
  return detail?.key.startsWith(`${prKey(row.repo, row.number)}@`) ? detail : null
}

function filesSection(row: PrRow, files: FileChange[]): HTMLElement {
  const list = document.createElement('div')
  list.className = 'ui-prins__files'
  renderFileList(list, { files, view: state.prefs.fileView, selectedKey: null, keyOf: (file) => file.path, actions: [], withBar: false, scope: SCOPE, folded: new Set(state.collapsedDirs) })
  list.addEventListener('click', (event) => {
    if (handleDirClick(event)) return
    const item = (event.target as Element).closest<HTMLElement>('.ui-file[data-index]')
    const path = item ? files[Number(item.dataset.index)]?.path : undefined
    if (!path) return
    openPrPage(row.repo, row.number, 'files')
    selectPrFile(path)
  })
  const element = section('Files changed', '', [list])
  const tools = document.createElement('span')
  tools.className = 'ui-prside__tools'
  tools.append(...viewTools([{ scope: SCOPE, files }]))
  slot(element, 'tail').replaceWith(tools)
  return element
}

// What the list does not have: who was asked, the checks one by one and the files, read when the row is selected.
export function inspectorDetail(row: PrRow): HTMLElement[] {
  const read = current(row)
  if (!read || read.loading) return [loadingBox('the details')]
  const detail = read.data?.detail
  if (!detail) return read.data?.detailError ? [Object.assign(document.createElement('div'), { className: 'ui-prins__note', textContent: `Details could not be read: ${read.data.detailError}` })] : []
  const nodes: HTMLElement[] = []
  const branches = document.createElement('div')
  branches.className = 'ui-prins__branches'
  branches.append(chip(detail.branch, 'label'), ' › ', chip(detail.base, 'label'), Object.assign(document.createElement('span'), { className: 'ui-prins__sums', textContent: `${detail.changedFiles} files +${detail.additions} −${detail.deletions}` }))
  nodes.push(branches)
  if (detail.reviewers.length > 0) nodes.push(section('Reviewers', '', detail.reviewers.map(reviewerRow)))
  if (detail.checks.length > 0) nodes.push(section('Checks', checksSummary(detail.checks), sortedChecks(detail.checks).map(checkLine)))
  if (detail.files.length > 0) {
    nodes.push(filesSection(row, detail.files.map((file) => ({ path: file.path, oldPath: null, status: file.status, additions: file.additions, deletions: file.deletions }))))
  }
  return nodes
}

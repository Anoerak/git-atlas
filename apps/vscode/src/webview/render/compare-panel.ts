import { shortHash } from '../../core/model/commit.ts'
import type { CommitRecord } from '../../core/model/commit.ts'
import type { CompareData } from '../../core/model/compare.ts'
import type { FileChange } from '../../core/model/status.ts'
import { WIP_HASH } from '../../core/model/graph.ts'
import { openCompare } from '../app/compare-flow.ts'
import { handleDirClick } from '../app/dirs.ts'
import { openNotesDialog } from '../app/notes-flow.ts'
import { openDiff } from '../app/open-diff.ts'
import { setView } from '../app/view.ts'
import { onAction } from '../dom/actions.ts'
import { byId, cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state, update, watch } from '../state/store.ts'
import { createBanner } from './compare-banner.ts'
import { renderFileList } from './file-list.ts'
import { viewTools } from './file-view-tools.ts'
import { selectRowByHash } from './graph-list.ts'
import { createSection, iconButton } from './section.ts'

const MINUS = '−'

function card(value: string, label: Node | string, tone: 'add' | 'del' | null): HTMLElement {
  const element = cloneTemplate('t-card')
  const valueElement = slot(element, 'value')
  valueElement.textContent = value
  if (tone) valueElement.classList.add(`ui-stat__value--${tone}`)
  slot(element, 'label').append(label)
  return element
}

function filesLabel(data: CompareData): Node {
  const label = document.createDocumentFragment()
  label.append('files ')
  const added = document.createElement('span')
  added.className = 'ui-stats__add'
  added.textContent = `+${data.additions}`
  const removed = document.createElement('span')
  removed.className = 'ui-stats__del'
  removed.textContent = ` ${MINUS}${data.deletions}`
  label.append(added, removed)
  return label
}

function renderCards(host: HTMLElement): void {
  const data = state.compare.data
  slot(host, 'cards').replaceChildren(...(data ? [card(String(data.targetCount), 'commits ahead', 'add'), card(String(data.baseCount), 'commits behind', 'del'), card(String(data.files.length), filesLabel(data), null)] : []))
}

function commitLinks(commits: CommitRecord[], tint: number): HTMLElement {
  const list = document.createElement('div')
  list.append(
    ...commits.map((commit) => {
      const link = cloneTemplate('t-commit-link')
      link.style.setProperty('--tint', `var(--ga-lane-${tint})`)
      link.querySelector('.ui-commit-link__subject')!.textContent = commit.subject
      link.querySelector('.ui-commit-link__hash')!.textContent = shortHash(commit.hash)
      link.addEventListener('click', () => {
        setView('graph')
        selectRowByHash(commit.hash)
      })
      return link
    }),
  )
  return list
}

// Files that would conflict come first, so the reason for the banner is the first thing in the list.
function orderedFiles(data: CompareData): FileChange[] {
  const conflicts = new Set(state.compare.preview?.conflicts ?? [])
  return [...data.files.filter((file) => conflicts.has(file.path)), ...data.files.filter((file) => !conflicts.has(file.path))]
}

function fileSection(data: CompareData): Node[] {
  const list = document.createElement('div')
  const files = orderedFiles(data)
  const keyOf = (file: { path: string }) => `compare:${file.path}`
  const conflicts = new Set(state.compare.preview?.conflicts ?? [])
  renderFileList(list, { files, view: state.prefs.fileView, selectedKey: state.selectedFile, keyOf, actions: [], withBar: true, conflicts, scope: 'compare', folded: new Set(state.collapsedDirs) })
  list.addEventListener('click', (event) => {
    if (handleDirClick(event)) return
    const row = (event.target as Element).closest<HTMLElement>('[data-index]')
    const file = row ? files[Number(row.dataset.index)] : undefined
    if (!file) return
    update({ selectedFile: keyOf(file) })
    openDiff({ type: 'compare', base: data.base, target: data.target, mergeBase: data.mergeBase, mode: data.mode, file })
  })
  return createSection({ id: 'compare:files', title: 'Files changed', count: data.files.length, tools: viewTools([{ scope: 'compare', files }]), body: [list] }).nodes
}

function groups(): Node[] {
  const { base, target, data, loading } = state.compare
  if (loading && !data) return [message('Comparing...', '')]
  if (!data) return [message('Choose two refs to compare', base && target ? '' : 'Pick a base and a branch, tag or commit.')]
  const nodes: Node[] = []
  if (data.onlyInTarget.length > 0 || data.targetCount > 0) {
    nodes.push(...createSection({ id: 'compare:target', title: `Only on ${target}`, count: data.targetCount, body: [commitLinks(data.onlyInTarget, 0)] }).nodes)
  }
  if (data.onlyInBase.length > 0 || data.baseCount > 0) {
    nodes.push(...createSection({ id: 'compare:base', title: `Only on ${base}`, count: data.baseCount, body: [commitLinks(data.onlyInBase, 2)] }).nodes)
  }
  nodes.push(...fileSection(data))
  return nodes
}

function message(title: string, text: string): HTMLElement {
  const box = cloneTemplate('t-empty')
  slot(box, 'title').textContent = title
  slot(box, 'text').textContent = text
  return box
}

export function initCompare(): void {
  const host = byId('compare-host')
  host.append(cloneFragment('t-compare'))
  const render = () => {
    const { base, target, mode } = state.compare
    slot(host, 'base').textContent = base ?? 'Select...'
    slot(host, 'target').textContent = target ?? 'Select...'
    for (const button of host.querySelectorAll<HTMLElement>('[data-action="compare-mode"]')) button.classList.toggle('is-active', button.dataset.mode === mode)
    renderCards(host)
    slot(host, 'banner').replaceChildren(...[createBanner(state.compare.preview)].filter((node): node is HTMLElement => node !== null))
    slot(host, 'groups').replaceChildren(...groups())
  }
  onAction('compare-worktree', () => {
    if (state.selected && state.selected !== WIP_HASH) openCompare(state.selected, 'HEAD', 'working-tree')
  })
  onAction('compare-notes', () => {
    const { base, target } = state.compare
    if (base && target) openNotesDialog(base, target)
  })
  watch(['compare', 'prefs', 'collapsedDirs', 'selectedFile'], render)
  render()
}

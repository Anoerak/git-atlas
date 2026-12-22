import { parsePatch, splitRows } from '../../core/diff/parse-patch.ts'
import type { PatchHunk, PatchLine } from '../../core/diff/parse-patch.ts'
import type { FilePatch } from '../../core/pr/github/fetch-pull-detail.ts'
import type { ReviewThread } from '../../core/pr/model/pull-conversation.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import type { DiffMode } from '../state/pr-page-state.ts'
import { threadBox } from './pr-page-timeline.ts'

const MARK = { add: '+', del: '−', context: '' } as const

function fillNumber(element: Element, value: number | undefined): void {
  element.textContent = value === undefined ? '' : String(value)
}

function unifiedLine(line: PatchLine): HTMLElement {
  const row = cloneTemplate('t-prp-diffline')
  row.dataset.kind = line.kind
  fillNumber(row.querySelector('.ui-prd__no--old')!, line.oldNo)
  fillNumber(row.querySelector('.ui-prd__no--new')!, line.newNo)
  row.querySelector('.ui-prd__mark')!.textContent = MARK[line.kind]
  row.querySelector('.ui-prd__code')!.textContent = line.text
  return row
}

function fillHalf(half: Element, line: PatchLine | undefined, side: 'old' | 'new'): void {
  const element = half as HTMLElement
  element.dataset.kind = line?.kind ?? 'empty'
  fillNumber(half.querySelector('.ui-prd__no')!, side === 'old' ? line?.oldNo : line?.newNo)
  half.querySelector('.ui-prd__mark')!.textContent = line ? MARK[line.kind] : ''
  half.querySelector('.ui-prd__code')!.textContent = line?.text ?? ''
}

function splitLine(left: PatchLine | undefined, right: PatchLine | undefined): HTMLElement {
  const row = cloneTemplate('t-prp-splitline')
  fillHalf(row.querySelector('.ui-prd__half--old')!, left, 'old')
  fillHalf(row.querySelector('.ui-prd__half--new')!, right, 'new')
  return row
}

// Review threads sit under the line they are about. One whose line is not in the diff goes to the end.
function hunkNodes(hunk: PatchHunk, mode: DiffMode, threads: Map<number, ReviewThread[]>, shown: Set<ReviewThread>): HTMLElement[] {
  const head = cloneTemplate('t-prp-hunk')
  head.textContent = hunk.header
  const under = (line: number | undefined): HTMLElement[] =>
    (line === undefined ? [] : (threads.get(line) ?? [])).filter((thread) => !shown.has(thread)).map((thread) => (shown.add(thread), threadBox(thread, false)))
  if (mode === 'unified') return [head, ...hunk.lines.flatMap((line) => [unifiedLine(line), ...under(line.newNo)])]
  return [head, ...splitRows(hunk.lines).flatMap((row) => [splitLine(row.left, row.right), ...under(row.right?.newNo)])]
}

export function diffNodes(file: FilePatch, mode: DiffMode, threads: readonly ReviewThread[]): HTMLElement[] {
  if (file.patch === undefined || file.patch === '') {
    const note = document.createElement('div')
    note.className = 'ui-prp__loading'
    note.textContent = file.status === 'R' ? 'This file was renamed without changes.' : 'There is no diff to show: the file is binary, empty or too large for GitHub to send.'
    return [note]
  }
  const parsed = parsePatch(file.patch)
  const byLine = new Map<number, ReviewThread[]>()
  for (const thread of threads) if (thread.line !== undefined) byLine.set(thread.line, [...(byLine.get(thread.line) ?? []), thread])
  const shown = new Set<ReviewThread>()
  const nodes = parsed.hunks.flatMap((hunk) => hunkNodes(hunk, mode, byLine, shown))
  const loose = threads.filter((thread) => !shown.has(thread))
  if (loose.length > 0) {
    const title = document.createElement('div')
    title.className = 'ui-prd__loose'
    title.textContent = 'Comments on lines that are not in this diff'
    nodes.push(title, ...loose.map((thread) => threadBox(thread, false)))
  }
  if (parsed.truncated) {
    const cut = document.createElement('div')
    cut.className = 'ui-prp__loading'
    cut.textContent = 'This diff is long, so only the first lines are shown. Open it on GitHub to see the rest.'
    nodes.push(cut)
  }
  return nodes
}

export function diffHead(file: FilePatch, mode: DiffMode): HTMLElement {
  const head = cloneTemplate('t-prp-diffhead')
  slot(head, 'path').textContent = file.oldPath ? `${file.oldPath} → ${file.path}` : file.path
  const sums = slot(head, 'sums')
  sums.replaceChildren(
    ...[
      file.additions > 0 ? Object.assign(document.createElement('span'), { className: 'is-add', textContent: `+${file.additions}` }) : null,
      file.deletions > 0 ? Object.assign(document.createElement('span'), { className: 'is-del', textContent: `−${file.deletions}` }) : null,
    ].filter((node): node is HTMLSpanElement => node !== null),
  )
  for (const item of head.querySelectorAll<HTMLElement>('[data-mode]')) {
    const on = item.dataset.mode === mode
    item.classList.toggle('is-active', on)
    item.setAttribute('aria-checked', String(on))
  }
  return head
}

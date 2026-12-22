import type { PullConversation, PullLabel } from '../../core/pr/model/pull-conversation.ts'
import type { PullDetail } from '../../core/pr/model/pull-detail.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { checkLine, checksSummary, sortedChecks } from './pr-page-checks.ts'
import { person, reviewerRow } from './pr-page-people.ts'

function section(title: string, tail: string, nodes: Node[]): HTMLElement | null {
  if (nodes.length === 0) return null
  const element = cloneTemplate('t-prp-aside-section')
  slot(element, 'title').textContent = title
  slot(element, 'tail').textContent = tail
  slot(element, 'body').append(...nodes)
  return element
}

function labelChip(name: string, color: string): HTMLElement {
  const chip = document.createElement('span')
  chip.className = 'ui-prlabel'
  chip.textContent = name
  // Only six hex digits get here: the mapper drops anything else.
  if (color !== '') chip.style.setProperty('--label', `#${color}`)
  return chip
}

function labelBox(labels: readonly PullLabel[]): HTMLElement {
  const box = document.createElement('div')
  box.className = 'ui-prlabels'
  box.append(...labels.map((label) => labelChip(label.name, label.color)))
  return box
}

function changesLine(detail: PullDetail, conversation: PullConversation | null): HTMLElement {
  const line = document.createElement('div')
  line.className = 'ui-prside__text'
  const part = (className: string, text: string): HTMLElement => Object.assign(document.createElement('span'), { className, textContent: text })
  line.append(`${plural(detail.changedFiles, 'file')} `, part('is-add', `+${detail.additions}`), ' ', part('is-del', `−${detail.deletions}`), conversation ? ` in ${plural(conversation.commitCount, 'commit')}` : '')
  return line
}

const plural = (count: number, word: string): string => `${count} ${word}${count === 1 ? '' : 's'}`

export function asideNodes(detail: PullDetail | null, conversation: PullConversation | null): HTMLElement[] {
  const checks = detail?.checks ?? []
  const labels = conversation?.labels ?? []
  const sections = [
    section('Reviewers', '', (detail?.reviewers ?? []).map(reviewerRow)),
    section('Assignees', '', (conversation?.assignees ?? []).map((login) => person(login, ''))),
    section('Labels', '', labels.length === 0 ? [] : [labelBox(labels)]),
    section('Checks', checks.length === 0 ? '' : checksSummary(checks), sortedChecks(checks).map(checkLine)),
    section('Changes', '', detail ? [changesLine(detail, conversation)] : []),
  ]
  return sections.filter((element): element is HTMLElement => element !== null)
}

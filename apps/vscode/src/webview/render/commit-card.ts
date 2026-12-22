import { relativeTime, shortDate } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { CommitCardData } from '../../core/model/tree.ts'
import { isMac } from '../app/platform.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'

const MAX_FILES = 4
const MINUS = '−'

function chip(name: string, remote: boolean): HTMLElement {
  const element = cloneTemplate('t-ref-chip')
  setIcon(element.querySelector('.ui-icon')!, remote ? 'cloud' : 'branch')
  slot(element, 'name').textContent = name
  return element
}

function fileLine(file: CommitCardData['files'][number]): HTMLElement {
  const element = cloneTemplate('t-card-file')
  const slash = file.path.lastIndexOf('/')
  slot(element, 'status').textContent = file.status
  slot(element, 'name').textContent = file.path.slice(slash + 1)
  slot(element, 'dir').textContent = slash < 0 ? '' : file.path.slice(0, slash)
  slot(element, 'add').textContent = file.additions ? `+${file.additions}` : ''
  slot(element, 'del').textContent = file.deletions ? `${MINUS}${file.deletions}` : ''
  return element
}

// The hover card of a commit: who and when, the message, its parents, the biggest files and the branches and tags that reach it.
export function createCommitCard(data: CommitCardData, now: number): HTMLElement {
  const { detail } = data
  const card = cloneTemplate('t-card-commit')
  fillAvatar(slot(card, 'avatar'), detail.authorName, data.authorAvatar)
  slot(card, 'who').textContent = detail.authorName
  slot(card, 'when').textContent = relativeTime(detail.authorTime, now)
  // The short form leaves the name room in a narrow card.
  slot(card, 'absolute').textContent = shortDate(detail.authorTime, now)
  slot(card, 'subject').textContent = detail.subject
  const body = detail.body.trim().split('\n')[0] ?? ''
  const message = slot(card, 'message')
  message.textContent = body
  message.hidden = body === ''
  slot(card, 'hash').textContent = shortHash(detail.hash)
  slot(card, 'parent-label').textContent = detail.parents.length > 1 ? 'parents' : 'parent'
  slot(card, 'parents').textContent = detail.parents.map(shortHash).join(' · ') || 'none'
  const size = (file: CommitCardData['files'][number]): number => (file.additions ?? 0) + (file.deletions ?? 0)
  const files = [...data.files].sort((a, b) => size(b) - size(a))
  const additions = files.reduce((sum, file) => sum + (file.additions ?? 0), 0)
  const deletions = files.reduce((sum, file) => sum + (file.deletions ?? 0), 0)
  slot(card, 'files-count').textContent = `${files.length} · +${additions} ${MINUS}${deletions}`
  const lines = files.slice(0, MAX_FILES).map(fileLine)
  if (files.length > MAX_FILES) {
    const more = document.createElement('div')
    more.className = 'ui-card__more'
    more.textContent = `and ${files.length - MAX_FILES} more`
    lines.push(more)
  }
  slot(card, 'files').replaceChildren(...lines)
  const refs = [...data.branches.map((name) => chip(name, false)), ...data.remotes.map((name) => chip(name, true))]
  slot(card, 'refs-count').textContent = `${data.branches.length + data.remotes.length} ${data.branches.length + data.remotes.length === 1 ? 'branch' : 'branches'}`
  slot(card, 'refs').replaceChildren(...refs)
  slot(card, 'tag').textContent = data.tags[0] ? `First in ${data.tags[0]}` : 'Not in any tag yet'
  slot(card, 'modifier').textContent = isMac ? '⌥' : 'Alt+'
  return card
}

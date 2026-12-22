import { shortName } from '../../core/format/name.ts'
import { absoluteTime } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import { actionInfo } from '../../core/rebase/actions.ts'
import { groupOf } from '../../core/rebase/groups.ts'
import type { PlanGroup } from '../../core/rebase/groups.ts'
import { composeMessage, splitMessage } from '../../core/rebase/message.ts'
import { messageOf } from '../../core/rebase/plan.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { ensureDetails, unionFiles } from './details.ts'
import { editMessage } from './edit.ts'
import { fillFiles } from './render-files.ts'
import { rb } from './store.ts'

// The editor fields are not redrawn while the user types in them, so the panel only draws again when what it shows changes.
let drawn = ''
// What the file list was last drawn from: the panel's key, the view and the folded folders.
let filesDrawn = ''

function fillSources(panel: HTMLElement, group: PlanGroup): void {
  const list = slot(panel, 'source-list')
  const rows = [group.head, ...group.members].reverse().map((hash) => {
    const commit = rb.index.get(hash)!
    const row = cloneTemplate('t-rb-source')
    slot(row, 'subject').textContent = commit.subject
    slot(row, 'hash').textContent = shortHash(hash)
    slot<HTMLButtonElement>(row, 'use').dataset.hash = hash
    fillAvatar(slot(row, 'avatar'), commit.authorName, commit.avatar)
    return row
  })
  list.replaceChildren(...rows)
}

// The message fields of the commit that holds the plan's message: a reworded commit, or the result of a squash.
function fillEditor(panel: HTMLElement, head: string, group: PlanGroup | null): void {
  const commit = rb.index.get(head)!
  const stored = rb.plan?.messages[head]
  const parts = splitMessage(stored ?? (group && group.members.length > 0 ? '' : messageOf(commit)))
  const subject = slot<HTMLInputElement>(panel, 'subject-input')
  const description = slot<HTMLTextAreaElement>(panel, 'description-input')
  subject.value = parts.subject
  description.value = parts.description
  subject.placeholder = commit.subject
  description.placeholder = group && group.members.length > 0 ? 'Optional. Git keeps all the messages unless you write one here.' : ''
  const send = () => {
    const text = composeMessage({ subject: subject.value, description: description.value }, commit.subject)
    editMessage(head, subject.value.trim() === '' && description.value.trim() === '' ? null : text)
  }
  subject.oninput = send
  description.oninput = send
}

export function useMessage(hash: string): void {
  const group = rb.selected && rb.plan ? groupOf(rb.plan, rb.index, rb.selected) : null
  const commit = rb.index.get(hash)
  if (!group || !commit) return
  editMessage(group.head, messageOf(commit))
  // The fields are filled again from the plan on the next draw.
  drawn = ''
}

export function renderPanel(): void {
  const host = byId('rb-panel')
  const { plan, source, selected, index } = rb
  const commit = selected ? index.get(selected) : undefined
  if (!plan || !source || !selected || !commit) {
    drawn = ''
    host.replaceChildren()
    return
  }
  const action = plan.actions[selected] ?? null
  const group = action === null ? null : groupOf(plan, index, selected)
  const squash = group !== null && group.members.length > 0
  const hashes = squash ? [group.head, ...group.members] : [selected]
  ensureDetails(hashes)
  const loaded = hashes.every((hash) => rb.details.has(hash))
  const editable = action === 'reword' || squash
  const files = unionFiles(hashes)
  const key = [selected, action, group?.head, group?.members.join(','), loaded].join('|')
  const filesKey = [key, rb.fileView, rb.folded.join('\n')].join('|')
  // Folding a folder or switching the view only draws the file list again, so what is typed in the fields stays.
  if (key === drawn) {
    if (filesKey !== filesDrawn) {
      filesDrawn = filesKey
      fillFiles(host.firstElementChild as HTMLElement, files, loaded, !squash)
    }
    return
  }
  drawn = key
  filesDrawn = filesKey

  const panel = cloneTemplate('t-rb-panel')
  const chip = slot(panel, 'chip')
  chip.classList.toggle('ui-rb-panel__chip--result', squash)
  setIcon(slot(panel, 'chip-icon'), squash ? 'merge' : action ? actionInfo(action).icon : 'commit')
  slot(panel, 'chip-text').textContent = squash ? 'Squashed result' : shortHash(selected)
  slot(panel, 'note').textContent = squash ? `${hashes.length} commits become 1` : action === 'drop' ? 'This commit is removed' : action === null ? 'Git does not replay this one' : ''
  slot(panel, 'info').hidden = editable
  slot(panel, 'editor').hidden = !editable
  slot(panel, 'sources').hidden = !squash
  if (editable) fillEditor(panel, squash ? group.head : selected, group)
  else {
    slot(panel, 'subject').textContent = commit.subject
    slot(panel, 'body').textContent = commit.body
    slot(panel, 'body').hidden = commit.body === ''
    slot(panel, 'who').textContent = shortName(commit.authorName)
    slot(panel, 'when').textContent = absoluteTime(commit.authorTime)
    fillAvatar(slot(panel, 'avatar'), commit.authorName, commit.avatar)
  }
  if (squash) fillSources(panel, group)
  slot(panel, 'files-title').textContent = squash ? 'Files in the result' : 'Files'
  fillFiles(panel, files, loaded, !squash)
  host.replaceChildren(panel)
}

import { shortHash } from '../../core/model/commit.ts'
import type { FileChange } from '../../core/model/status.ts'
import { handleDirClick } from '../app/dirs.ts'
import { modifierLabel, hasModifier } from '../app/platform.ts'
import { perform } from '../app/perform.ts'
import { insertMessage, requestMessage } from '../app/write-message.ts'
import { onAction } from '../dom/actions.ts'
import { byId, cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state, update, watch } from '../state/store.ts'
import { renderFileList } from './file-list.ts'
import { viewTools } from './file-view-tools.ts'
import { rebaseBanner } from './rebase-progress.ts'
import type { FileAction } from './file-list.ts'
import type { Group } from './changes-actions.ts'
import { GROUP_ACTIONS, openFileDiff, paths, runDirAction, runFileAction } from './changes-actions.ts'
import { createSection, iconButton } from './section.ts'

function renderGroup(group: Group, title: string, files: FileChange[], tools: HTMLElement[]): Node[] {
  const key = (file: FileChange) => `${group}:${file.path}`
  const list = document.createElement('div')
  renderFileList(list, { files, view: state.prefs.fileView, selectedKey: state.selectedFile, keyOf: key, actions: GROUP_ACTIONS[group], withBar: false, scope: group, folded: new Set(state.collapsedDirs) })
  list.addEventListener('click', (event) => {
    const target = event.target as Element
    const dir = target.closest<HTMLElement>('[data-dir-path]')
    const dirButton = dir ? target.closest<HTMLElement>('[data-file-action]') : null
    if (dir && dirButton) {
      event.stopPropagation()
      void runDirAction(group, files.filter((file) => file.path.startsWith(dir.dataset.dirPath!)), dirButton.dataset.fileAction as FileAction)
      return
    }
    if (handleDirClick(event)) return
    const row = target.closest<HTMLElement>('[data-index]')
    const file = row ? files[Number(row.dataset.index)] : undefined
    if (!file) return
    const button = target.closest<HTMLElement>('[data-file-action]')
    if (button) {
      event.stopPropagation()
      void runFileAction(group, file, button.dataset.fileAction as FileAction)
      return
    }
    update({ selectedFile: key(file) })
    openFileDiff(group, file)
  })
  return createSection({ id: `changes:${group}`, title, count: files.length, tools, body: [list] }).nodes
}

function renderStashes(): Node[] {
  const stashes = state.refs?.stashes ?? []
  if (stashes.length === 0) return []
  const rows = stashes.map((stash) => {
    const row = cloneTemplate('t-stash-row')
    row.querySelector('.ui-file__name')!.textContent = stash.ref
    row.querySelector('.ui-file__dir')!.textContent = stash.message
    row.addEventListener('click', (event) => {
      const button = (event.target as Element).closest<HTMLElement>('[data-stash-action]')
      if (!button) return
      void perform({ kind: button.dataset.stashAction === 'apply' ? 'stashApply' : 'stashDrop', ref: stash.ref })
    })
    return row
  })
  return createSection({ id: 'changes:stashes', title: 'Stashes', count: stashes.length, body: rows }).nodes
}

function buildGroups(): Node[] {
  const status = state.status
  if (!status) return []
  const nodes: Node[] = []
  const banner = rebaseBanner(status)
  if (banner) nodes.push(banner)
  const paired = (files: FileChange[], untracked: boolean) => files.map((file) => ({ path: file.path, untracked }))
  // One set of List, Tree and fold buttons for all the groups, in the header of the first one.
  let view = viewTools([
    { scope: 'conflicted', files: status.conflicted },
    { scope: 'staged', files: status.staged },
    { scope: 'changed', files: status.changed },
    { scope: 'untracked', files: status.untracked },
  ])
  const headerTools = (tools: HTMLElement[]): HTMLElement[] => {
    const own = [...view, ...tools]
    view = []
    return own
  }
  if (status.conflicted.length > 0) nodes.push(...renderGroup('conflicted', 'Merge conflicts', status.conflicted, headerTools([])))
  if (status.staged.length > 0) nodes.push(...renderGroup('staged', 'Staged changes', status.staged, headerTools([iconButton('x', 'Unstage all', () => void perform({ kind: 'unstageAll' }))])))
  if (status.changed.length > 0) {
    const tools = [
      iconButton('undo', 'Discard all', () => void perform({ kind: 'discard', files: paired(status.changed, false) })),
      iconButton('plus', 'Stage all', () => void perform({ kind: 'stage', paths: paths(status.changed) })),
    ]
    nodes.push(...renderGroup('changed', 'Changes', status.changed, headerTools(tools)))
  }
  if (status.untracked.length > 0) nodes.push(...renderGroup('untracked', 'Untracked', status.untracked, headerTools([iconButton('plus', 'Stage all', () => void perform({ kind: 'stage', paths: paths(status.untracked) }))])))
  nodes.push(...renderStashes())
  if (nodes.length === 0) nodes.push(emptyState())
  return nodes
}

function emptyState(): HTMLElement {
  const box = cloneTemplate('t-empty')
  slot(box, 'title').textContent = 'Working tree clean'
  slot(box, 'text').textContent = 'Nothing to commit.'
  return box
}

export function initChanges(): void {
  const host = byId('changes-host')
  host.append(cloneFragment('t-changes'))
  const message = slot<HTMLTextAreaElement>(host, 'message')
  const amend = slot<HTMLInputElement>(host, 'amend')
  const submit = host.querySelector<HTMLButtonElement>('[data-action="commit"]')!
  const write = slot<HTMLButtonElement>(host, 'write')
  let writing = false
  // Hooks can run for a while, so the box says what is going on instead of looking stuck.
  let committing = false

  const syncCommit = () => {
    const staged = state.status?.staged.length ?? 0
    slot(host, 'commit-label').textContent = committing ? 'Committing...' : amend.checked ? 'Amend commit' : staged > 0 ? `Commit ${staged} staged` : 'Commit'
    submit.disabled = state.busy || !state.status || (!amend.checked && staged === 0)
    submit.title = amend.checked
      ? 'Rewrite the last commit with anything staged. An empty message keeps the current one'
      : staged > 0 ? 'Commit the staged changes' : 'Stage some changes first'
    write.hidden = !state.settings.copilotMessages
    write.classList.toggle('is-working', writing)
    write.disabled = writing || state.busy || !state.status || (!amend.checked && staged === 0)
    write.title = writing ? 'Copilot is writing the message...' : !amend.checked && staged === 0 ? 'Stage some changes first' : 'Write the message with Copilot'
  }

  const render = () => {
    const status = state.status
    const branch = status?.branch ?? 'detached HEAD'
    slot(host, 'hint').textContent = committing ? 'Running hooks and committing...' : `Committing to ${branch} · ${modifierLabel}↵ to commit`
    const label = slot(host, 'amend-label')
    label.textContent = status?.headHash ? `Amend previous commit (${shortHash(status.headHash)})` : 'Amend previous commit'
    amend.closest('label')!.hidden = !status?.headHash
    slot(host, 'groups').replaceChildren(...buildGroups())
    syncCommit()
  }

  const commit = async () => {
    if (committing) return
    committing = true
    render()
    const done = await perform({ kind: 'commit', message: message.value, amend: amend.checked })
    committing = false
    // The message stays in the box when the commit fails, so a hook can be fixed and the commit tried again.
    if (done) {
      message.value = ''
      amend.checked = false
    }
    render()
  }
  const writeMessage = async () => {
    const repo = state.repo
    if (!repo || writing) return
    writing = true
    syncCommit()
    const text = await requestMessage(repo, amend.checked)
    writing = false
    syncCommit()
    if (text) insertMessage(message, text)
  }
  onAction('write-message', writeMessage)
  onAction('commit', commit)
  onAction('stash', () => void perform({ kind: 'stash' }))
  message.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' && hasModifier(event)) void commit()
  })
  amend.addEventListener('change', syncCommit)
  watch(['status', 'refs', 'busy', 'selectedFile', 'prefs', 'collapsedDirs'], render)
  watch(['settings'], syncCommit)
  render()
}

import { shortHash } from '../../core/model/commit.ts'
import { groups, planSteps, summarize } from '../../core/rebase/groups.ts'
import { splitMessage } from '../../core/rebase/message.ts'
import { headline, stopText } from '../../core/rebase/text.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { createButton, createFrame, createNote, hideDialog, showDialog } from '../render/dialog-frame.ts'
import { previewRow } from '../render/preview-row.ts'
import { request } from '../rpc.ts'
import { pushedCount, shortLabel } from './render-bottom.ts'
import { hideNotice, showNotice } from './notice.ts'
import { patch, rb } from './store.ts'

const MAX_ROWS = 4
const NOTE = 'Runs git rebase -i, so hooks and conflicts behave as in a terminal. Undo last action takes a finished rebase back.'

function planRows(): HTMLElement[] {
  const { plan, source, index, check } = rb
  if (!plan || !source) return []
  const rows: HTMLElement[] = []
  const all = groups(plan, index)
  for (const group of all.filter((item) => item.members.length > 0)) {
    const subject = group.message ? splitMessage(group.message).subject : index.get(group.head)!.subject
    rows.push(previewRow('merge', 'ok', `Squash ${group.members.map(shortHash).join(', ')} into ${shortHash(group.head)}: ${subject}`, '', false))
  }
  for (const group of all.filter((item) => item.members.length === 0 && item.message)) rows.push(previewRow('edit', 'ok', `Reword ${shortHash(group.head)}: ${splitMessage(group.message!).subject}`))
  const dropped = planSteps(plan, index).filter((step) => step.action === 'drop')
  for (const step of dropped.slice(0, MAX_ROWS)) rows.push(previewRow('trash', '', `Drop ${shortHash(step.hash)}: ${index.get(step.hash)!.subject}`))
  if (dropped.length > MAX_ROWS) rows.push(previewRow('trash', '', `and ${dropped.length - MAX_ROWS} more dropped`))
  for (const step of planSteps(plan, index).filter((item) => item.action === 'edit')) rows.push(previewRow('file', '', `Stop to edit ${shortHash(step.hash)}: ${index.get(step.hash)!.subject}`))
  const stop = stopText(check, planSteps(plan, index), index)
  if (stop) rows.push(previewRow('warn', 'warn', stop, 'changed on both sides'))
  const pushed = pushedCount()
  if (pushed > 0 && source.upstream) rows.push(previewRow('cloud', 'warn', `${pushed} ${pushed === 1 ? 'commit is' : 'commits are'} already on ${source.upstream}`, 'their hashes change'))
  return rows
}

function forceBanner(): HTMLElement | null {
  const { source } = rb
  if (!source || pushedCount() === 0) return null
  const banner = cloneTemplate('t-rb-force')
  slot(banner, 'title').textContent = 'The branch needs a force push afterwards'
  const lease = 'Git Atlas pushes with --force-with-lease, which refuses if someone else pushed in the meantime.'
  slot(banner, 'text').textContent = source.forcePushAllowed ? lease : `${lease} Force push is off in VS Code (git.allowForcePush).`
  if (!source.forcePushAllowed) {
    const button = createButton('Turn on force push', 'rb-allow-force')
    button.classList.add('ui-button--small')
    slot(banner, 'button-host').append(button)
  }
  return banner
}

function checkbox(text: string, checked: boolean, option: 'autostash' | 'backup'): HTMLElement {
  const row = cloneTemplate('t-rb-check')
  const input = row.querySelector('input')!
  input.checked = checked
  input.addEventListener('change', () => patch({ options: { ...rb.options, [option]: input.checked } }))
  row.querySelector('span')!.textContent = text
  return row
}

function optionRows(): HTMLElement[] {
  const { source } = rb
  if (!source) return []
  const rows: HTMLElement[] = []
  if (source.stashable > 0) {
    const kept = source.untracked > 0 ? ` (the ${source.untracked} untracked ${source.untracked === 1 ? 'file stays' : 'files stay'} where ${source.untracked === 1 ? 'it is' : 'they are'})` : ''
    rows.push(checkbox(`Stash my ${source.stashable} uncommitted ${source.stashable === 1 ? 'change' : 'changes'} first and bring them back afterwards${kept}`, rb.options.autostash, 'autostash'))
  }
  rows.push(checkbox(`Keep a backup branch, ${source.backupName}`, rb.options.backup, 'backup'))
  return rows
}

export function openConfirm(): void {
  const { source, plan, index } = rb
  if (!source || !plan) return
  const frame = createFrame('rebase', 'medium')
  frame.title.textContent = `Rebase ${source.branch} onto ${shortLabel(source.label)}`
  frame.sub.textContent = `${headline(summarize(plan, index))} · replayed on top of ${shortHash(source.base.hash)}`
  const preview = document.createElement('div')
  preview.className = 'ui-preview'
  preview.replaceChildren(...planRows())
  const banner = forceBanner()
  frame.body.append(preview, ...(banner ? [banner] : []), ...optionRows())
  frame.foot.append(createNote(NOTE), createButton('Cancel', 'dialog-close'), createButton('Start rebase', 'rb-confirm', { primary: true, icon: 'run' }))
  showDialog(frame)
}

// Runs the plan. The editor closes once the rebase is under way, ended or stopped; a plan git refuses to start stays open.
export async function startRebase(): Promise<void> {
  const { source, plan, index, repo } = rb
  if (!source || !plan || rb.running) return
  patch({ running: true })
  document.querySelectorAll<HTMLButtonElement>('#dialog-host button').forEach((button) => (button.disabled = true))
  hideNotice()
  try {
    const action = { kind: 'rebaseRun' as const, onto: source.base.hash, label: shortLabel(source.label), head: source.headHash, steps: planSteps(plan, index), options: rb.options }
    const result = await request('run', { repo, action })
    if (result.ok || result.stopped) {
      await request('closePage', { message: result.message, level: result.ok ? 'info' : 'warning' })
      return
    }
    hideDialog()
    showNotice(result.message ?? 'The rebase did not start.', result.output === true)
  } catch (error) {
    hideDialog()
    showNotice(error instanceof Error ? error.message : String(error))
  }
  patch({ running: false })
}

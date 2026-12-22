import { actionForKey } from '../../core/rebase/actions.ts'
import { hideDialog } from '../render/dialog-frame.ts'
import { byId } from '../dom/template.ts'
import { onAction } from '../dom/actions.ts'
import { request } from '../rpc.ts'
import { openConfirm, startRebase } from './confirm.ts'
import { toggleDir, foldAll } from './dirs.ts'
import { changeAction, isPlanEdited, resetPlan, setAutoSquash } from './edit.ts'
import { wasDropped } from './drag.ts'
import { load } from './load.ts'
import { hideNotice, showOutput } from './notice.ts'
import { chooseAction, closePicker, openPicker } from './picker.ts'
import { useMessage } from './render-panel.ts'
import { patch, rb } from './store.ts'

export function select(hash: string): void {
  if (hash !== rb.selected) patch({ selected: hash })
}

const hashOfRow = (element: Element): string | undefined => element.closest<HTMLElement>('.ui-rb-row')?.dataset.hash

// Moves the selection by whole rows through the commits git replays.
export function moveSelection(step: number): void {
  if (!rb.plan) return
  const hashes = rb.plan.order
  const at = rb.selected ? hashes.indexOf(rb.selected) : -1
  const next = hashes[Math.max(0, Math.min(hashes.length - 1, at + step))]
  if (next) select(next)
}

export function setSelectedAction(key: string): void {
  const action = actionForKey(key)
  if (action && rb.selected && rb.plan?.actions[rb.selected] !== undefined) changeAction(rb.selected, action)
}

async function chooseBase(): Promise<void> {
  if (!rb.source) return
  const value = await request('pick', { repo: rb.repo, request: { kind: 'ref', title: 'Rebase onto', exclude: rb.source.branch || null } })
  if (typeof value === 'string' && value !== '' && value !== rb.onto) await load(value)
}

async function allowForcePush(): Promise<void> {
  if (!rb.source) return
  await request('setSetting', { change: { key: 'allowForcePush', value: true } })
  patch({ source: { ...rb.source, forcePushAllowed: true } })
  hideDialog()
  openConfirm()
}

export function registerActions(): void {
  byId('rb-rows').addEventListener('click', (event) => {
    const hash = hashOfRow(event.target as Element)
    if (hash && !wasDropped() && !(event.target as Element).closest('button')) select(hash)
  })
  onAction('rb-action', (button) => {
    const hash = hashOfRow(button)
    if (!hash) return
    select(hash)
    openPicker(hash, button)
  })
  onAction('rb-set-action', (item) => chooseAction(item.dataset.value))
  onAction('rb-autosquash', (button) => {
    if (!isPlanEdited()) setAutoSquash(button.getAttribute('aria-checked') !== 'true')
  })
  onAction('rb-reset', () => resetPlan())
  onAction('rb-close', () => void request('closePage', { message: null, level: 'info' }))
  onAction('rb-start', () => openConfirm())
  onAction('rb-confirm', () => void startRebase())
  onAction('rb-allow-force', () => void allowForcePush())
  onAction('rb-pick-onto', () => void chooseBase())
  onAction('rb-use-message', (button) => useMessage(button.dataset.hash ?? ''))
  onAction('rb-file-view', (button) => patch({ fileView: button.dataset.mode === 'tree' ? 'tree' : 'list' }))
  onAction('rb-toggle-dir', (row) => toggleDir(row.dataset.dir ?? ''))
  onAction('rb-fold-dirs', () => foldAll())
  onAction('dialog-close', () => {
    if (!rb.running) hideDialog()
  })
  onAction('rb-notice-close', () => hideNotice())
  onAction('rb-notice-output', () => showOutput())
  document.addEventListener('click', (event) => {
    if (!(event.target as Element).closest('.ui-rb-picker, .ui-rb-action')) closePicker()
  })
}

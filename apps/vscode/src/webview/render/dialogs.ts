import { onAction } from '../dom/actions.ts'
import { closeMergeDialog, confirmMerge, setMergeMode } from '../app/merge-flow.ts'
import { closeNotesDialog, copyNotes, openNotesInEditor, pickNotesRef, setNotesOptions, setNotesTab } from '../app/notes-flow.ts'
import {
  closeHealthDialog,
  deleteTicked,
  pickHealthBase,
  setHealthFilter,
  setHealthKind,
  setHealthQuery,
  toggleHealthAll,
  toggleHealthBranch,
} from '../app/health-flow.ts'
import { closeMoveDialog, confirmMove } from '../app/move-flow.ts'
import { checkoutTarget, closePickDialog, confirmPick, setPickOption } from '../app/pick-flow.ts'
import { branchFromEntry, closeReflogDialog, restoreEntry, undoFromDialog } from '../app/reflog-flow.ts'
import { closeWhereDialog, copyWhere, pickBranchFromWhere } from '../app/where-flow.ts'
import type { NotesGroup } from '../../core/model/notes.ts'
import { state, watch } from '../state/store.ts'
import type { NotesTab } from '../state/app-state.ts'
import type { HealthFilter } from '../../core/health/filter.ts'
import type { HealthBranch } from '../../core/model/health.ts'
import { hideDialog, showDialog, trapFocus } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'
import { createHealthView } from './health-dialog.ts'
import { createMergeView } from './merge-dialog.ts'
import { createMoveView } from './move-dialog.ts'
import { createNotesView } from './notes-dialog.ts'
import { createPickView } from './pick-dialog.ts'
import { createReflogView } from './reflog-dialog.ts'
import { createWhereView } from './where-dialog.ts'

type DialogKind = 'merge' | 'notes' | 'reflog' | 'health' | 'where' | 'pick' | 'move'

const VIEWS: Record<DialogKind, () => { frame: DialogFrame; sync: () => void }> = {
  merge: createMergeView,
  notes: createNotesView,
  reflog: createReflogView,
  health: createHealthView,
  where: createWhereView,
  pick: createPickView,
  move: createMoveView,
}

interface OpenView {
  kind: DialogKind
  frame: DialogFrame
  sync: () => void
}

let current: OpenView | null = null

function closeDialogs(): void {
  closeMergeDialog()
  closeNotesDialog()
  closeReflogDialog()
  closeHealthDialog()
  closeWhereDialog()
  closePickDialog()
  closeMoveDialog()
}

function openKind(): DialogKind | null {
  if (state.mergeDialog) return 'merge'
  if (state.notesDialog) return 'notes'
  if (state.reflogDialog) return 'reflog'
  if (state.healthDialog) return 'health'
  if (state.whereDialog) return 'where'
  if (state.pickDialog) return 'pick'
  return state.moveDialog ? 'move' : null
}

function render(): void {
  const kind = openKind()
  if (kind === null) {
    if (current) hideDialog()
    current = null
    return
  }
  if (current?.kind !== kind) {
    current = { kind, ...VIEWS[kind]() }
    current.frame.root.addEventListener('mousedown', (event) => {
      if (event.target === current?.frame.root) closeDialogs()
    })
    showDialog(current.frame)
  }
  current.frame.root.dataset.mode = state.mode
  current.sync()
}

export function initDialogs(): void {
  onAction('dialog-close', closeDialogs)
  onAction('merge-confirm', () => void confirmMerge())
  onAction('merge-mode', (element) => setMergeMode(element.dataset.mode as 'ff' | 'no-ff'))
  onAction('notes-pick', (element) => void pickNotesRef(element.dataset.side as 'from' | 'to'))
  onAction('notes-group', (element) => setNotesOptions({ group: element.dataset.group as NotesGroup }))
  onAction('notes-tab', (element) => setNotesTab(element.dataset.tab as NotesTab))
  onAction('reflog-undo', undoFromDialog)
  onAction('reflog-restore', (element) => restoreEntry(Number(element.closest<HTMLElement>('.ui-reflog__row')?.dataset.index)))
  onAction('reflog-branch', (element) => branchFromEntry(Number(element.closest<HTMLElement>('.ui-reflog__row')?.dataset.index)))
  onAction('health-kind', (element) => setHealthKind(element.dataset.kind as HealthBranch['kind']))
  onAction('health-filter', (element) => setHealthFilter(element.dataset.filter as HealthFilter))
  onAction('health-toggle', (element) => toggleHealthBranch(element.closest<HTMLElement>('.ui-health__row')?.dataset.name ?? ''))
  onAction('health-all', toggleHealthAll)
  onAction('health-base', () => void pickHealthBase())
  onAction('health-delete', () => void deleteTicked())
  onAction('where-copy', copyWhere)
  onAction('where-pick', () => void pickBranchFromWhere())
  onAction('pick-confirm', () => void confirmPick())
  onAction('pick-checkout-target', () => void checkoutTarget())
  onAction('pick-where', (element) => setPickOption({ checkout: element.dataset.mode === 'checkout' }))
  onAction('move-confirm', () => void confirmMove())
  onAction('notes-copy', copyNotes)
  onAction('notes-open', openNotesInEditor)
  document.addEventListener('change', (event) => {
    const box = event.target as HTMLInputElement
    if (box.dataset.action === 'notes-option') setNotesOptions({ [box.dataset.option as 'hash' | 'author' | 'body']: box.checked })
    if (box.dataset.action === 'pick-option') setPickOption({ record: box.checked })
  })
  document.addEventListener('input', (event) => {
    const field = event.target as HTMLInputElement
    if (field.dataset.slot === 'query' && current?.kind === 'health') setHealthQuery(field.value)
  })
  document.addEventListener('keydown', (event) => {
    if (!current) return
    if (event.key === 'Escape') closeDialogs()
    else if (event.key === 'Tab') trapFocus(event, current.frame.root)
  })
  watch(['mergeDialog', 'notesDialog', 'reflogDialog', 'healthDialog', 'whereDialog', 'pickDialog', 'moveDialog', 'mode', 'notice', 'busy'], render)
}

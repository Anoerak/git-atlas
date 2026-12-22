import { isDeletable, tickedBranches, visibleBranches } from '../../core/health/filter.ts'
import type { HealthFilter } from '../../core/health/filter.ts'
import type { DeleteItem, HealthBranch } from '../../core/model/health.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import type { HealthDialogState } from '../state/app-state.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { clearNotice } from './notices.ts'
import { perform } from './perform.ts'

const FRESH: HealthDialogState = { data: null, error: null, kind: 'branch', filter: 'all', query: '', selected: [], base: null }

let sequence = 0

function patch(change: Partial<HealthDialogState>): void {
  if (state.healthDialog) update({ healthDialog: { ...state.healthDialog, ...change } })
}

async function load(): Promise<void> {
  const dialog = state.healthDialog
  const repo = state.repo
  if (!dialog || !repo) return
  const seq = ++sequence
  try {
    const data = await request('health', { repo, base: dialog.base })
    if (seq === sequence) patch({ data, error: null, selected: [] })
  } catch (error) {
    if (seq === sequence) patch({ data: null, error: error instanceof Error ? error.message : String(error) })
  }
}

export function openHealthDialog(): void {
  clearNotice()
  update({ ...NO_DIALOGS, healthDialog: FRESH })
  void load()
}

export function closeHealthDialog(): void {
  sequence += 1
  update({ healthDialog: null })
}

// Another kind of branch is another list, so what was ticked is dropped.
export function setHealthKind(kind: HealthBranch['kind']): void {
  patch({ kind, selected: [] })
}

export function setHealthFilter(filter: HealthFilter): void {
  patch({ filter })
}

export function setHealthQuery(query: string): void {
  patch({ query })
}

export function toggleHealthBranch(fullName: string): void {
  const dialog = state.healthDialog
  if (!dialog) return
  patch({ selected: dialog.selected.includes(fullName) ? dialog.selected.filter((name) => name !== fullName) : [...dialog.selected, fullName] })
}

// Ticks every branch in view that can be deleted, or unticks them when they all are ticked.
export function toggleHealthAll(): void {
  const dialog = state.healthDialog
  if (!dialog?.data) return
  const view = { kind: dialog.kind, filter: dialog.filter, query: dialog.query }
  const names = visibleBranches(dialog.data.branches, view).filter(isDeletable).map((branch) => branch.fullName)
  const all = names.length > 0 && names.every((name) => dialog.selected.includes(name))
  patch({ selected: all ? dialog.selected.filter((name) => !names.includes(name)) : [...new Set([...dialog.selected, ...names])] })
}

export async function pickHealthBase(): Promise<void> {
  const repo = state.repo
  if (!repo || !state.healthDialog) return
  const picked = await request('pick', { repo, request: { kind: 'ref', title: 'Compare the branches with', exclude: null } })
  if (typeof picked !== 'string') return
  patch({ base: picked, selected: [] })
  void load()
}

const itemOf = (branch: HealthBranch): DeleteItem => ({ name: branch.name, hash: branch.hash, remote: branch.remote, unmerged: !branch.merged })

// The dialog stays open: the host asks its question over the editor, and the list is read again afterwards.
export async function deleteTicked(): Promise<void> {
  const dialog = state.healthDialog
  if (!dialog?.data) return
  const items = tickedBranches(dialog.data.branches, { kind: dialog.kind, filter: dialog.filter, query: dialog.query }, dialog.selected).map(itemOf)
  if (items.length === 0) return
  await perform({ kind: 'deleteBranches', items, base: dialog.data.base })
  await load()
}

import type { NotesOptions } from '../../core/model/notes.ts'
import { buildReleaseNotes } from '../../core/notes/markdown.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import type { NotesDialogState, NotesTab } from '../state/app-state.ts'
import { copyText } from './copy.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { perform } from './perform.ts'

const DEFAULT_OPTIONS: NotesOptions = { group: 'pull-request', hash: true, author: true, body: false }

let sequence = 0

function patch(change: Partial<NotesDialogState>): void {
  if (state.notesDialog) update({ notesDialog: { ...state.notesDialog, ...change } })
}

async function load(): Promise<void> {
  const dialog = state.notesDialog
  const repo = state.repo
  if (!dialog || !repo) return
  const seq = ++sequence
  patch({ data: null, error: null })
  try {
    const data = await request('releaseNotes', { repo, from: dialog.from, to: dialog.to })
    if (seq === sequence) patch({ data })
  } catch (error) {
    if (seq === sequence) patch({ error: error instanceof Error ? error.message : String(error) })
  }
}

export function openNotesDialog(from: string, to: string): void {
  update({ ...NO_DIALOGS, notesDialog: { from, to, data: null, error: null, options: DEFAULT_OPTIONS, tab: 'markdown' } })
  void load()
}

export function closeNotesDialog(): void {
  sequence += 1
  update({ notesDialog: null })
}

export function setNotesOptions(options: Partial<NotesOptions>): void {
  if (state.notesDialog) patch({ options: { ...state.notesDialog.options, ...options } })
}

export function setNotesTab(tab: NotesTab): void {
  patch({ tab })
}

export async function pickNotesRef(side: 'from' | 'to'): Promise<void> {
  const repo = state.repo
  if (!repo || !state.notesDialog) return
  const title = side === 'from' ? 'Release notes from (older ref)' : 'Release notes to'
  const picked = await request('pick', { repo, request: { kind: 'ref', title, exclude: null } })
  if (typeof picked !== 'string') return
  patch(side === 'from' ? { from: picked } : { to: picked })
  void load()
}

function markdown(): string {
  const dialog = state.notesDialog
  return dialog?.data ? buildReleaseNotes(dialog.data, dialog.options).markdown : ''
}

export function copyNotes(): void {
  const text = markdown()
  if (text !== '') void copyText(text)
}

export function openNotesInEditor(): void {
  const text = markdown()
  if (text !== '') void perform({ kind: 'openMarkdown', text })
}

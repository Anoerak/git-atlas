import type { AppState } from '../state/app-state.ts'

// Opening one dialog closes the others: spread this first, then the dialog being opened.
export const NO_DIALOGS: Pick<
  AppState,
  'mergeDialog' | 'notesDialog' | 'reflogDialog' | 'healthDialog' | 'whereDialog' | 'pickDialog' | 'moveDialog'
> = {
  mergeDialog: null,
  notesDialog: null,
  reflogDialog: null,
  healthDialog: null,
  whereDialog: null,
  pickDialog: null,
  moveDialog: null,
}

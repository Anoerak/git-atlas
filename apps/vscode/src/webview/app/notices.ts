import { update } from '../state/store.ts'

const INFO_TIMEOUT_MS = 6000
let timer: ReturnType<typeof setTimeout> | undefined

export function showNotice(kind: 'info' | 'error', text: string, output = false): void {
  clearTimeout(timer)
  update({ notice: { kind, text, ...(output ? { output } : {}) } })
  if (kind === 'info') timer = setTimeout(clearNotice, INFO_TIMEOUT_MS)
}

export function clearNotice(): void {
  clearTimeout(timer)
  update({ notice: null })
}

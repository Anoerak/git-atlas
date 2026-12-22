import { byId, slot } from '../dom/template.ts'
import { request } from '../rpc.ts'

let output = false

export function showNotice(text: string, hasOutput = false): void {
  const notice = byId('rb-notice')
  output = hasOutput
  slot(notice, 'text').textContent = text
  slot(notice, 'output').hidden = !hasOutput
  notice.hidden = false
}

export function hideNotice(): void {
  byId('rb-notice').hidden = true
}

export function showOutput(): void {
  if (output) void request('showOutput', {})
}

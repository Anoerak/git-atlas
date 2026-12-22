import { showNotice } from './notices.ts'
import { perform } from './perform.ts'

export async function copyText(text: string): Promise<void> {
  if (await perform({ kind: 'copy', text })) showNotice('info', 'Copied to the clipboard.')
}
